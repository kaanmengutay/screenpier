; Extends the installer that Tauri generates, so that uninstalling leaves nothing behind.
; Texts are in English.nsh and Turkish.nsh. This file needs a UTF-8 BOM; those must not
; have one, because Tauri adds it.

; List every removed file instead of hiding the list behind a button.
ShowUninstDetails show

!define MUI_UNCONFIRMPAGE_TEXT_TOP "$(uninstallSummary)"
!define MUI_CUSTOMFUNCTION_UNGUIINIT un.SelectDeleteAppData

!define FIREWALL_RULES "SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules"

; Sets $R0 to 1 if a Windows Firewall rule names the installed program, else to 0.
; Reading the rules needs no administrator rights; removing them does.
!macro FindFirewallRule
  StrCpy $R0 0
  StrCpy $R1 0
  StrCpy $R2 "|App=$INSTDIR\${MAINBINARYNAME}.exe|"
  ${Do}
    ClearErrors
    EnumRegValue $R3 HKLM "${FIREWALL_RULES}" $R1
    ${If} ${Errors}
    ${OrIf} $R3 == ""
      ${ExitDo}
    ${EndIf}
    ReadRegStr $R4 HKLM "${FIREWALL_RULES}" $R3
    System::Call 'shlwapi::StrStrIW(w R4, w R2) p .R5'
    ${If} $R5 <> 0
      StrCpy $R0 1
      ${ExitDo}
    ${EndIf}
    IntOp $R1 $R1 + 1
  ${Loop}
  ClearErrors
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Each update leaves its downloaded installer in the temporary folder.
  ${If} $UpdateMode <> 1
    ${Do}
      ClearErrors
      FindFirst $R0 $R1 "$TEMP\${PRODUCTNAME}-*-updater-*"
      FindClose $R0
      ${If} $R1 == ""
        ${ExitDo}
      ${EndIf}
      RMDir /r "$TEMP\$R1"
      ${If} ${Errors}
        ${ExitDo}
      ${EndIf}
    ${Loop}
    ClearErrors
  ${EndIf}

  ; WebView2 can hold its files for a moment after the app was closed, and then the
  ; first attempt to delete them leaves some behind.
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    StrCpy $R0 0
    ${While} $R0 < 40
      ${IfNot} ${FileExists} "$APPDATA\${BUNDLEID}\*.*"
      ${AndIfNot} ${FileExists} "$LOCALAPPDATA\${BUNDLEID}\*.*"
        ${ExitWhile}
      ${EndIf}
      Sleep 250
      RMDir /r "$APPDATA\${BUNDLEID}"
      RMDir /r "$LOCALAPPDATA\${BUNDLEID}"
      IntOp $R0 $R0 + 1
    ${EndWhile}
    ${If} $R0 = 40
      DetailPrint "$(dataNotDeleted)"
      DetailPrint "$APPDATA\${BUNDLEID}"
      DetailPrint "$LOCALAPPDATA\${BUNDLEID}"
    ${EndIf}
    ClearErrors
  ${EndIf}

  ; Windows adds a rule when the user allows the app through the firewall. The rule is
  ; still needed if the installer runs this to replace one version with another
  ; ($EXEDIR is $INSTDIR then), and nobody can answer in silent or passive mode.
  ${If} $UpdateMode <> 1
  ${AndIf} $PassiveMode <> 1
  ${AndIf} $EXEDIR != $INSTDIR
  ${AndIfNot} ${Silent}
    !insertmacro FindFirewallRule
    ${If} $R0 = 1
      ${If} ${Cmd} `MessageBox MB_YESNO|MB_ICONQUESTION "$(firewallQuestion)" IDYES`
        ExecShellWait "runas" "$SYSDIR\netsh.exe" 'advfirewall firewall delete rule name=all program="$INSTDIR\${MAINBINARYNAME}.exe"' SW_HIDE
        !insertmacro FindFirewallRule
      ${EndIf}
      ${If} $R0 = 1
        DetailPrint "$(firewallKept)"
      ${Else}
        DetailPrint "$(firewallRemoved)"
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend
