#define Version "0.1.0"
[Setup]
AppId=umutlab.EkranOku
AppName=Ekran Oku
AppVersion={#Version}
AppPublisher=umutlab
AppPublisherURL=https://github.com/umutlab/ekran-oku
DefaultDirName={localappdata}\Programs\Ekran Oku
DefaultGroupName=Ekran Oku
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
SetupIconFile=assets\icon.ico
UninstallDisplayIcon={app}\Ekran Oku.exe
OutputDir=release
OutputBaseFilename=Ekran-Oku-Setup-x64
Compression=zip
SolidCompression=no
VersionInfoVersion={#Version}.0

[Languages]
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "Ekran Oku.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "THIRD-PARTY.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "assets\ekran-oku.png"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "translate-en_tr-1_5\model\model.bin"; DestDir: "{app}\translate-en_tr-1_5\model"; Flags: ignoreversion
Source: "translate-en_tr-1_5\model\shared_vocabulary.txt"; DestDir: "{app}\translate-en_tr-1_5\model"; Flags: ignoreversion
Source: "translate-en_tr-1_5\sentencepiece.model"; DestDir: "{app}\translate-en_tr-1_5"; Flags: ignoreversion
Source: "translate-en_tr-1_5\metadata.json"; DestDir: "{app}\translate-en_tr-1_5"; Flags: ignoreversion
Source: "translate-en_tr-1_5\README.md"; DestDir: "{app}\translate-en_tr-1_5"; Flags: ignoreversion

[Icons]
Name: "{group}\Ekran Oku"; Filename: "{app}\Ekran Oku.exe"
Name: "{autodesktop}\Ekran Oku"; Filename: "{app}\Ekran Oku.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\Ekran Oku.exe"; Description: "{cm:LaunchProgram,Ekran Oku}"; Flags: nowait postinstall skipifsilent
