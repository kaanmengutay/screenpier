//! The latest captured frame. It stays on the GPU; pixels are read back only
//! when the encoder or the preview asks for them, already scaled and converted.
//!
//! The Direct3D 11 video processor does the work. Where it is missing (for
//! example in some virtual machines) the same steps run on the CPU.

use super::Image;
use std::mem::ManuallyDrop;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{Interface, Result};
use yuv::{
    BufferStoreMut, YuvBiPlanarImageMut, YuvConversionMode, YuvRange, YuvStandardMatrix,
    bgra_to_yuv_nv12,
};

type Size = (u32, u32);

/// Pixel layout of the image that is read back.
#[derive(Clone, Copy, PartialEq)]
enum Format {
    Nv12,
    Bgra,
}

impl Format {
    fn dxgi(self) -> DXGI_FORMAT {
        match self {
            Self::Nv12 => DXGI_FORMAT_NV12,
            Self::Bgra => DXGI_FORMAT_B8G8R8A8_UNORM,
        }
    }

    /// Bytes per row and number of rows.
    fn layout(self, (width, height): Size) -> (usize, usize) {
        match self {
            Self::Nv12 => (width as usize, height as usize * 3 / 2),
            Self::Bgra => (width as usize * 4, height as usize),
        }
    }
}

pub struct Frames {
    gpu: Mutex<Option<Gpu>>,
    /// Number of the latest frame; 0 until the first one arrives.
    sequence: AtomicU32,
    /// Frames captured since the last query.
    count: AtomicU32,
    arrived: Box<dyn Fn() + Send + Sync>,
}

struct Gpu {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    latest: ID3D11Texture2D,
    size: Size,
    /// One for the encoder, one for the preview.
    converters: Vec<Converter>,
    use_cpu: bool,
}

// The context is only used while holding the mutex in `Frames`, and the device
// is switched to multithread protection.
unsafe impl Send for Gpu {}

impl Frames {
    /// `arrived` is called on the capture thread after every frame.
    pub fn new(arrived: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            gpu: Mutex::default(),
            sequence: AtomicU32::new(0),
            count: AtomicU32::new(0),
            arrived: Box::new(arrived),
        }
    }

    pub fn sequence(&self) -> u32 {
        self.sequence.load(Ordering::Acquire)
    }

    pub fn take_count(&self) -> u32 {
        self.count.swap(0, Ordering::Relaxed)
    }

    /// Keeps a copy of the frame on the GPU. The captured texture itself has to
    /// go back to Windows, or capturing stops.
    pub(super) fn store(
        &self,
        device: &ID3D11Device,
        context: &ID3D11DeviceContext,
        frame: &ID3D11Texture2D,
        size: Size,
    ) -> Result<()> {
        {
            let mut slot = self.gpu.lock().unwrap();
            if slot.as_ref().is_none_or(|gpu| gpu.size != size) {
                *slot = Some(Gpu::new(device, context, size)?);
            }
            if let Some(gpu) = &*slot {
                unsafe {
                    context.CopyResource(&gpu.latest, frame);
                    // The copy has to be submitted before the frame is released.
                    context.Flush();
                }
            }
            let next = self.sequence.load(Ordering::Relaxed).wrapping_add(1).max(1);
            self.sequence.store(next, Ordering::Release);
        }
        self.count.fetch_add(1, Ordering::Relaxed);
        (self.arrived)();
        Ok(())
    }

    /// Latest frame as NV12 (BT.709, limited range), at most `max_width` wide.
    pub fn nv12(&self, max_width: u32, pixels: &mut Vec<u8>) -> Option<Image> {
        self.read(Format::Nv12, max_width, pixels)
    }

    /// Latest frame as BGRA, at most `max_width` wide.
    pub fn bgra(&self, max_width: u32, pixels: &mut Vec<u8>) -> Option<Image> {
        self.read(Format::Bgra, max_width, pixels)
    }

    fn read(&self, format: Format, max_width: u32, pixels: &mut Vec<u8>) -> Option<Image> {
        let mut slot = self.gpu.lock().ok()?;
        let gpu = slot.as_mut()?;
        let sequence = self.sequence();
        let size = fit(gpu.size, max_width)?;
        let done = if gpu.use_cpu {
            gpu.read_with_cpu(format, size, pixels)
        } else {
            gpu.read(format, size, pixels).or_else(|error| {
                eprintln!("video processor unavailable, using the CPU: {error}");
                gpu.use_cpu = true;
                gpu.converters.clear();
                gpu.read_with_cpu(format, size, pixels)
            })
        };
        if let Err(error) = done {
            eprintln!("could not read the frame: {error}");
            return None;
        }
        Some(Image {
            width: size.0,
            height: size.1,
            sequence,
        })
    }

    /// Frees what the encoder needed; the latest frame is kept.
    pub fn release_nv12(&self) {
        if let Ok(mut slot) = self.gpu.lock()
            && let Some(gpu) = slot.as_mut()
        {
            gpu.converters.retain(|c| c.format != Format::Nv12);
        }
    }
}

/// Size after scaling down to `max_width`. NV12 requires even dimensions.
fn fit((width, height): Size, max_width: u32) -> Option<Size> {
    let (width, height) = if width > max_width {
        (max_width, (height * max_width).div_ceil(width))
    } else {
        (width, height)
    };
    let size = (width & !1, height & !1);
    (size.0 > 0 && size.1 > 0).then_some(size)
}

impl Gpu {
    fn new(device: &ID3D11Device, context: &ID3D11DeviceContext, size: Size) -> Result<Self> {
        unsafe {
            let _ = context
                .cast::<ID3D11Multithread>()?
                .SetMultithreadProtected(true);
        }
        Ok(Self {
            device: device.clone(),
            context: context.clone(),
            latest: texture(device, Format::Bgra, size, false)?,
            size,
            converters: Vec::new(),
            use_cpu: false,
        })
    }

    fn read(&mut self, format: Format, size: Size, pixels: &mut Vec<u8>) -> Result<()> {
        let ready = self
            .converters
            .iter()
            .position(|c| c.format == format && c.size == size);
        let index = match ready {
            Some(index) => index,
            None => {
                self.converters.retain(|c| c.format != format);
                self.converters.push(Converter::new(self, format, size)?);
                self.converters.len() - 1
            }
        };
        let converter = &self.converters[index];
        converter.convert()?;
        copy_out(
            &self.context,
            &converter.output,
            &converter.staging,
            format.layout(size),
            pixels,
        )
    }

    /// Reads the whole frame and takes the nearest pixel for each output pixel.
    fn read_with_cpu(&self, format: Format, size: Size, pixels: &mut Vec<u8>) -> Result<()> {
        let staging = texture(&self.device, Format::Bgra, self.size, true)?;
        let mut full = Vec::new();
        let layout = Format::Bgra.layout(self.size);
        copy_out(&self.context, &self.latest, &staging, layout, &mut full)?;

        let (width, height) = (size.0 as usize, size.1 as usize);
        let mut scaled = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            let row = &full[y * self.size.1 as usize / height * layout.0..][..layout.0];
            for x in 0..width {
                let at = x * self.size.0 as usize / width * 4;
                scaled.extend_from_slice(&row[at..at + 4]);
            }
        }
        if format == Format::Bgra {
            *pixels = scaled;
            return Ok(());
        }

        pixels.resize(width * height * 3 / 2, 0);
        let (y_plane, uv_plane) = pixels.split_at_mut(width * height);
        let mut image = YuvBiPlanarImageMut {
            y_plane: BufferStoreMut::Borrowed(y_plane),
            y_stride: size.0,
            uv_plane: BufferStoreMut::Borrowed(uv_plane),
            uv_stride: size.0,
            width: size.0,
            height: size.1,
        };
        bgra_to_yuv_nv12(
            &mut image,
            &scaled,
            size.0 * 4,
            YuvRange::Limited,
            YuvStandardMatrix::Bt709,
            YuvConversionMode::Balanced,
        )
        .map_err(|error| {
            windows::core::Error::new(windows::Win32::Foundation::E_FAIL, error.to_string())
        })
    }
}

/// Scales and converts the latest frame on the GPU.
struct Converter {
    format: Format,
    size: Size,
    context: ID3D11VideoContext1,
    processor: ID3D11VideoProcessor,
    input: ID3D11VideoProcessorInputView,
    view: ID3D11VideoProcessorOutputView,
    output: ID3D11Texture2D,
    staging: ID3D11Texture2D,
}

impl Converter {
    fn new(gpu: &Gpu, format: Format, size: Size) -> Result<Self> {
        let device: ID3D11VideoDevice = gpu.device.cast()?;
        let context: ID3D11VideoContext1 = gpu.context.cast()?;
        let output = texture(&gpu.device, format, size, false)?;
        let rate = DXGI_RATIONAL {
            Numerator: 60,
            Denominator: 1,
        };
        let content = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
            InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
            InputFrameRate: rate,
            InputWidth: gpu.size.0,
            InputHeight: gpu.size.1,
            OutputFrameRate: rate,
            OutputWidth: size.0,
            OutputHeight: size.1,
            Usage: D3D11_VIDEO_USAGE_PLAYBACK_NORMAL,
        };
        let input_desc = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
            ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
            ..Default::default()
        };
        let output_desc = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
            ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
            ..Default::default()
        };
        let (mut input, mut view) = (None, None);
        unsafe {
            let list = device.CreateVideoProcessorEnumerator(&content)?;
            let processor = device.CreateVideoProcessor(&list, 0)?;
            device.CreateVideoProcessorInputView(
                &gpu.latest,
                &list,
                &input_desc,
                Some(&mut input),
            )?;
            device.CreateVideoProcessorOutputView(&output, &list, &output_desc, Some(&mut view))?;

            // No driver "enhancements": the picture must look like the screen.
            context.VideoProcessorSetStreamAutoProcessingMode(&processor, 0, false);
            context.VideoProcessorSetStreamFrameFormat(
                &processor,
                0,
                D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
            );
            context.VideoProcessorSetStreamColorSpace1(
                &processor,
                0,
                DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
            );
            context.VideoProcessorSetOutputColorSpace1(
                &processor,
                match format {
                    Format::Nv12 => DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709,
                    Format::Bgra => DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
                },
            );
            Ok(Self {
                format,
                size,
                context,
                processor,
                input: input.ok_or_else(windows::core::Error::empty)?,
                view: view.ok_or_else(windows::core::Error::empty)?,
                staging: texture(&gpu.device, format, size, true)?,
                output,
            })
        }
    }

    fn convert(&self) -> Result<()> {
        let mut stream = D3D11_VIDEO_PROCESSOR_STREAM {
            Enable: true.into(),
            pInputSurface: ManuallyDrop::new(Some(self.input.clone())),
            ..Default::default()
        };
        unsafe {
            let done = self.context.VideoProcessorBlt(
                &self.processor,
                &self.view,
                0,
                std::slice::from_ref(&stream),
            );
            ManuallyDrop::drop(&mut stream.pInputSurface);
            done
        }
    }
}

/// `readable`: a staging texture that the CPU can map.
fn texture(
    device: &ID3D11Device,
    format: Format,
    (width, height): Size,
    readable: bool,
) -> Result<ID3D11Texture2D> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: format.dxgi(),
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: if readable {
            D3D11_USAGE_STAGING
        } else {
            D3D11_USAGE_DEFAULT
        },
        BindFlags: if readable {
            0
        } else {
            D3D11_BIND_RENDER_TARGET.0 as u32
        },
        CPUAccessFlags: if readable {
            D3D11_CPU_ACCESS_READ.0 as u32
        } else {
            0
        },
        MiscFlags: 0,
    };
    let mut texture = None;
    unsafe { device.CreateTexture2D(&desc, None, Some(&mut texture))? };
    texture.ok_or_else(windows::core::Error::empty)
}

/// Copies a texture to memory with no padding between rows.
fn copy_out(
    context: &ID3D11DeviceContext,
    source: &ID3D11Texture2D,
    staging: &ID3D11Texture2D,
    (row, rows): (usize, usize),
    pixels: &mut Vec<u8>,
) -> Result<()> {
    unsafe {
        context.CopyResource(staging, source);
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        context.Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
        pixels.clear();
        pixels.reserve_exact(row * rows);
        for y in 0..rows {
            let start = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize);
            pixels.extend_from_slice(std::slice::from_raw_parts(start, row));
        }
        context.Unmap(staging, 0);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Format, Frames, fit};
    use crate::capture::Session;
    use std::sync::Arc;
    use std::time::Duration;

    // Needs a screen: cargo test -- --ignored
    #[test]
    #[ignore]
    fn cpu_and_gpu_give_the_same_picture() {
        let (sender, arrived) = std::sync::mpsc::channel();
        let frames = Arc::new(Frames::new(move || {
            let _ = sender.send(());
        }));
        let session = Session::start("monitor:1", frames.clone(), Box::new(|| {})).unwrap();
        arrived.recv_timeout(Duration::from_secs(5)).unwrap();
        session.stop();

        let mut slot = frames.gpu.lock().unwrap();
        let gpu = slot.as_mut().unwrap();
        let size = fit(gpu.size, 1920).unwrap();
        for format in [Format::Nv12, Format::Bgra] {
            let (mut fast, mut slow) = (Vec::new(), Vec::new());
            gpu.read(format, size, &mut fast).unwrap();
            gpu.read_with_cpu(format, size, &mut slow).unwrap();
            assert_eq!(fast.len(), slow.len());
            // Alpha is not used, so only the colours are compared.
            let skip_alpha = format == Format::Bgra;
            let total: u64 = fast
                .iter()
                .zip(&slow)
                .enumerate()
                .filter(|(i, _)| !skip_alpha || i % 4 != 3)
                .map(|(_, (a, b))| u64::from(a.abs_diff(*b)))
                .sum();
            let average = total as f64 / fast.len() as f64;
            assert!(average < 2.0, "average difference {average}");
        }
    }

    #[test]
    fn frames_are_scaled_down_to_even_sizes() {
        assert_eq!(fit((1920, 1080), 1920), Some((1920, 1080)));
        assert_eq!(fit((3840, 2160), 1920), Some((1920, 1080)));
        assert_eq!(fit((1936, 1048), 1920), Some((1920, 1040)));
        assert_eq!(fit((801, 601), 1920), Some((800, 600)));
        assert_eq!(fit((1, 1), 1920), None);
    }
}
