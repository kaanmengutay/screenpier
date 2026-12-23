# Contributing

*Türkçe özet aşağıda.*

Thanks for helping. You do not have to write code: a clear bug report or a test on a device
we do not have helps just as much. Issues and pull requests can be in English or Turkish.
Please follow the [code of conduct](CODE_OF_CONDUCT.md).

## Reporting

- **Bug or idea:** open an [issue](https://github.com/kaanmengutay/screenpier/issues/new/choose).
  Search first; somebody may have written it already.
- **Security problem:** report it privately, see [SECURITY.md](SECURITY.md).

Issues are public. Remove addresses and private content from screenshots.

## Changing the code

1. For anything larger than a small fix, open an issue first so we can agree on the
   approach. This saves you work that may not be accepted.
2. Fork the repository and set it up as described under "Building from source" in the
   [README](README.md). Make a branch for your change.
3. Read [docs/architecture.md](docs/architecture.md) to find your way around, and the rules
   in [AGENTS.md](AGENTS.md). They are the same for people and AI tools.
4. Run `npm run check` and the matching steps in
   [docs/test-scenarios.md](docs/test-scenarios.md).
5. Open a pull request. Say what changed, what you tested and on which devices. The same
   checks run there automatically; for your first pull request the maintainer has to
   start them.

Keep a pull request to one topic. AI tools are welcome, but you answer for the result: read
all of it and test it yourself.

The maintainer decides what is merged and when a version is released. By contributing, you
agree that your work is published under the project's [MIT license](LICENSE).

## Türkçe özet

- Kod yazman şart değil: anlaşılır bir hata bildirimi veya bizde olmayan bir cihazda deneme de çok işe yarar.
- Hata ve fikir için [issue aç](https://github.com/kaanmengutay/screenpier/issues/new/choose), Türkçe yazabilirsin. Güvenlik açığını [SECURITY.md](SECURITY.md)'deki yoldan gizlice bildir.
- Küçük düzeltmeler dışında önce issue aç, nasıl yapılacağını konuşalım.
- Depoyu fork'la, ayrı bir dalda çalış, `npm run check` geçsin, sonra pull request aç.
- Yapay zekâ kullanabilirsin, ama sonucu okuyup denemek senin sorumluluğunda.
- Katkın projenin [MIT lisansı](LICENSE) ile yayınlanır.
