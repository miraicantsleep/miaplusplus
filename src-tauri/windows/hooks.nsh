; Optional automatic background startup during first-time interactive Windows install.
; Skipped during silent updates (/S) or if startup is already configured.

!macro NSIS_HOOK_POSTINSTALL
  IfSilent _miapp_skip_autostart
  ClearErrors
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "MIA++"
  IfErrors 0 _miapp_skip_autostart
  MessageBox MB_YESNO|MB_ICONQUESTION "Start MIA++ automatically in the background when you sign in to Windows?$\r$\n$\r$\nYou can change this anytime from your profile menu in MIA++." IDNO _miapp_skip_autostart
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "MIA++" '"$INSTDIR\${MAINBINARYNAME}.exe" --background'
  _miapp_skip_autostart:
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "MIA++"
!macroend
