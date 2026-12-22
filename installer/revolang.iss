; REVOLANG v0.1.0 — Full Multi-Step Branded Windows Setup Installer (Inno Setup 6)
; Wizard steps:
;   Welcome -> License Agreement -> Info Before -> Destination Folder ->
;   Select Components -> Start Menu Folder -> Additional Tasks ->
;   Ready to Install -> Installing -> Info After -> Finish (Launch REVOLANG IDLE)

#define MyAppName "REVOLANG"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "techabbayi | Sr Digital Telugu (AI Lab School India)"
#define MyAppURL "https://github.com/techabbayi/revolang"
#define MyAppCopyright "Copyright (C) 2026 techabbayi | Sr Digital Telugu — Telugu Developer Community, on behalf of AI Lab School India (https://github.com/AI-LAB-SCHOOL-INDIA)"
#define MyAppExeName "revo.exe"
#define MyAppIdleName "revo-idle.exe"

[Setup]
AppId={{8D6A2E5C-4B9E-4F1D-A7C2-9E0B3F51A201}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppCopyright={#MyAppCopyright}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
DefaultDirName={localappdata}\REVOLANG
DefaultGroupName={#MyAppName}
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\dist
OutputBaseFilename=REVOLANG-Setup-{#MyAppVersion}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
SetupIconFile=..\assets\revo.ico
UninstallDisplayIcon={app}\assets\revo.ico
WizardImageFile=..\assets\wizard-banner.bmp
WizardSmallImageFile=..\assets\wizard-small.bmp
LicenseFile=..\installer\EULA.txt
InfoBeforeFile=..\installer\INFO_BEFORE.txt
InfoAfterFile=..\installer\INFO_AFTER.txt
ChangesEnvironment=yes
ChangesAssociations=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Types]
Name: "full"; Description: "Full installation (recommended — CLI, REVOLANG IDLE, Docs, Examples, VS Code Extension)"
Name: "compact"; Description: "Compact installation (CLI & REPL only)"
Name: "custom"; Description: "Custom installation"; Flags: iscustom

[Components]
Name: "core"; Description: "REVOLANG Compiler, Interpreter, Bytecode VM & LSP (required)"; Types: full compact custom; Flags: fixed
Name: "idle"; Description: "REVOLANG IDLE — Desktop IDE (like Python IDLE)"; Types: full custom
Name: "examples"; Description: "Example .revo Programs (9 samples)"; Types: full custom
Name: "docs"; Description: "Complete Programming Guide, CLI & Stdlib Reference"; Types: full custom
Name: "vscode"; Description: "VS Code IDE Extension (syntax highlighting, snippets, LSP)"; Types: full custom

[Tasks]
Name: "addtopath"; Description: "Automatically add REVOLANG to User PATH (recommended)"; GroupDescription: "System integration:"
Name: "desktopicon"; Description: "Create a Desktop shortcut for REVOLANG IDLE"; GroupDescription: "Shortcuts:"; Components: idle
Name: "assocrevo"; Description: "Associate .revo files with REVOLANG (adds 'Edit with REVOLANG IDLE' menu)"; GroupDescription: "System integration:"
Name: "vscodeext"; Description: "Auto-install REVOLANG extension into Visual Studio Code (if detected)"; GroupDescription: "IDE integration:"; Components: vscode
Name: "installgcc"; Description: "Auto-install C linker (WinLibs gcc) if missing — needed for native .exe builds"; GroupDescription: "Optional prerequisites:"; Flags: unchecked

[Files]
Source: "..\target\release\revo.exe"; DestDir: "{app}\bin"; Components: core; Flags: ignoreversion
Source: "..\target\release\revo-lsp.exe"; DestDir: "{app}\bin"; Components: core; Flags: ignoreversion
Source: "..\target\release\revo-idle.exe"; DestDir: "{app}\bin"; Components: idle; Flags: ignoreversion
Source: "..\assets\revo.ico"; DestDir: "{app}\assets"; Components: core; Flags: ignoreversion
Source: "..\assets\revo-logo.png"; DestDir: "{app}\assets"; Components: core; Flags: ignoreversion
Source: "..\examples\*.revo"; DestDir: "{app}\examples"; Components: examples; Flags: ignoreversion
Source: "..\templates\new_file.revo"; DestDir: "{app}\templates"; Components: core; Flags: ignoreversion
Source: "..\docs\guide\REVOLANG-COMPLETE-GUIDE.md"; DestDir: "{app}\docs"; Components: docs; Flags: ignoreversion
Source: "..\docs\cli-reference.md"; DestDir: "{app}\docs"; Components: docs; Flags: ignoreversion
Source: "..\docs\stdlib-reference.md"; DestDir: "{app}\docs"; Components: docs; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Components: core; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Components: core; Flags: ignoreversion
Source: "..\vscode-extension\*"; DestDir: "{app}\vscode-extension"; Components: vscode; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\REVOLANG IDLE"; Filename: "{app}\bin\{#MyAppIdleName}"; IconFilename: "{app}\assets\revo.ico"; Comment: "Write, run, format, and compile .revo programs"; Components: idle
Name: "{group}\REVOLANG Interactive REPL"; Filename: "{app}\bin\{#MyAppExeName}"; IconFilename: "{app}\assets\revo.ico"; Comment: "Launch REVOLANG interactive shell"; Components: core
Name: "{group}\REVOLANG Examples"; Filename: "{app}\examples"; Components: examples
Name: "{group}\REVOLANG Complete Guide"; Filename: "{app}\docs\REVOLANG-COMPLETE-GUIDE.md"; Components: docs
Name: "{group}\Uninstall REVOLANG"; Filename: "{uninstallexe}"
Name: "{autodesktop}\REVOLANG IDLE"; Filename: "{app}\bin\{#MyAppIdleName}"; IconFilename: "{app}\assets\revo.ico"; Comment: "REVOLANG Desktop IDE"; Components: idle; Tasks: desktopicon

[Registry]
; Per-user .revo system file type (like Python .py files — double-click to run, right-click "Edit with REVOLANG IDLE", Right-Click -> New -> REVOLANG File)
Root: HKCU; Subkey: "Software\Classes\.revo"; ValueType: string; ValueName: ""; ValueData: "REVOLANG.SourceFile"; Flags: uninsdeletevalue; Tasks: assocrevo
Root: HKCU; Subkey: "Software\Classes\.revo"; ValueType: string; ValueName: "Content Type"; ValueData: "text/plain"; Tasks: assocrevo
Root: HKCU; Subkey: "Software\Classes\.revo"; ValueType: string; ValueName: "PerceivedType"; ValueData: "text"; Tasks: assocrevo
Root: HKCU; Subkey: "Software\Classes\.revo\ShellNew"; ValueType: string; ValueName: "FileName"; ValueData: "{app}\templates\new_file.revo"; Flags: uninsdeletekey; Tasks: assocrevo
Root: HKCU; Subkey: "Software\Classes\REVOLANG.SourceFile"; ValueType: string; ValueName: ""; ValueData: "REVOLANG File"; Flags: uninsdeletekey; Tasks: assocrevo
Root: HKCU; Subkey: "Software\Classes\REVOLANG.SourceFile"; ValueType: string; ValueName: "FriendlyTypeName"; ValueData: "REVOLANG File"; Tasks: assocrevo
Root: HKCU; Subkey: "Software\Classes\REVOLANG.SourceFile\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\assets\revo.ico,0"; Tasks: assocrevo
Root: HKCU; Subkey: "Software\Classes\REVOLANG.SourceFile\shell\open"; ValueType: string; ValueName: ""; ValueData: "Run with REVOLANG"; Tasks: assocrevo
Root: HKCU; Subkey: "Software\Classes\REVOLANG.SourceFile\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\bin\{#MyAppExeName}"" ""%1"""; Tasks: assocrevo
Root: HKCU; Subkey: "Software\Classes\REVOLANG.SourceFile\shell\EditWithIdle"; ValueType: string; ValueName: ""; ValueData: "Edit with REVOLANG IDLE"; Components: idle; Tasks: assocrevo
Root: HKCU; Subkey: "Software\Classes\REVOLANG.SourceFile\shell\EditWithIdle\Icon"; ValueType: string; ValueName: ""; ValueData: "{app}\assets\revo.ico,0"; Components: idle; Tasks: assocrevo
Root: HKCU; Subkey: "Software\Classes\REVOLANG.SourceFile\shell\EditWithIdle\command"; ValueType: string; ValueName: ""; ValueData: """{app}\bin\{#MyAppIdleName}"" ""%1"""; Components: idle; Tasks: assocrevo

[Run]
Filename: "{app}\bin\{#MyAppIdleName}"; Description: "Launch REVOLANG IDLE now"; Components: idle; Flags: nowait postinstall skipifsilent
Filename: "{app}\bin\{#MyAppExeName}"; Description: "Open REVOLANG Interactive REPL"; Flags: nowait postinstall skipifsilent unchecked

[Code]
const
  EnvironmentKey = 'Environment';

procedure AddToUserPath(Dir: string);
var
  Paths: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, EnvironmentKey, 'Path', Paths) then
    Paths := '';

  if Pos(';' + Uppercase(Dir) + ';', ';' + Uppercase(Paths) + ';') > 0 then
    Exit;

  if (Paths <> '') and (Copy(Paths, Length(Paths), 1) <> ';') then
    Paths := Paths + ';';
  Paths := Paths + Dir;

  RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvironmentKey, 'Path', Paths);
end;

procedure RemoveFromUserPath(Dir: string);
var
  Paths, UpperPaths, Target: string;
  P: Integer;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, EnvironmentKey, 'Path', Paths) then
    Exit;

  UpperPaths := ';' + Uppercase(Paths) + ';';
  Target := ';' + Uppercase(Dir) + ';';
  P := Pos(Target, UpperPaths);
  if P > 0 then
  begin
    Delete(Paths, P, Length(Dir) + 1);
    if (Length(Paths) > 0) and (Copy(Paths, Length(Paths), 1) = ';') then
      Delete(Paths, Length(Paths), 1);
    RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvironmentKey, 'Path', Paths);
  end;
end;

procedure InstallVSCodeExtension();
var
  ExtRoot, TargetDir: string;
  ResultCode: Integer;
begin
  ExtRoot := ExpandConstant('{%USERPROFILE}\.vscode\extensions');
  if not DirExists(ExtRoot) then
    Exit;

  TargetDir := ExtRoot + '\revolang.revolang-vscode-{#MyAppVersion}';
  if DirExists(TargetDir) then
    DelTree(TargetDir, True, True, True);

  Exec(
    ExpandConstant('{sys}\xcopy.exe'),
    '"' + ExpandConstant('{app}\vscode-extension') + '" "' + TargetDir + '" /E /I /Y /Q',
    '',
    SW_HIDE,
    ewWaitUntilTerminated,
    ResultCode
  );
end;

procedure EnsureNativeLinker();
var
  ResultCode: Integer;
begin
  // Only downloads WinLibs gcc via winget if not already available.
  Exec(
    ExpandConstant('{sys}\where.exe'),
    'gcc.exe',
    '',
    SW_HIDE,
    ewWaitUntilTerminated,
    ResultCode
  );
  if ResultCode = 0 then
    Exit;

  Exec(
    'winget.exe',
    'install --id BrechtSanders.WinLibs.POSIX.UCRT --exact --silent --accept-source-agreements --accept-package-agreements',
    '',
    SW_SHOW,
    ewWaitUntilTerminated,
    ResultCode
  );
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    if WizardIsTaskSelected('addtopath') then
      AddToUserPath(ExpandConstant('{app}\bin'));
    if WizardIsTaskSelected('vscodeext') then
      InstallVSCodeExtension();
    if WizardIsTaskSelected('installgcc') then
      EnsureNativeLinker();
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  TargetDir: string;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    RemoveFromUserPath(ExpandConstant('{app}\bin'));
    TargetDir := ExpandConstant('{%USERPROFILE}\.vscode\extensions\revolang.revolang-vscode-{#MyAppVersion}');
    if DirExists(TargetDir) then
      DelTree(TargetDir, True, True, True);
  end;
end;
