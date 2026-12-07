!macro NSIS_HOOK_PREUNINSTALL
  nsExec::ExecToLog 'taskkill /F /IM "kinglight.exe"'
  Sleep 500
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  RMDir /r "$LOCALAPPDATA\com.zzdevxx.kinglight"
  RMDir /r "$APPDATA\com.zzdevxx.kinglight"
!macroend
