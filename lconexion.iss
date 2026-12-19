[Setup]
AppName=L Conexión
AppVersion=0.1.0
DefaultDirName={userpf}\L Conexion
PrivilegesRequired=lowest
OutputBaseFilename=LConexion-Setup
DisableProgramGroupPage=yes

[Files]
Source: "target\release\pestana.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\L Conexión"; Filename: "{app}\pestana.exe"
Name: "{userstartup}\L Conexión"; Filename: "{app}\pestana.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\pestana.exe"; Description: "Abrir L Conexión"; Flags: nowait postinstall skipifsilent