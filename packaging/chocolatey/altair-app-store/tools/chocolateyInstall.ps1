$ErrorActionPreference = 'Stop'

$packageName  = 'altair-app-store'
$version      = '0.7.2'
$url64        = "https://github.com/dcryptoniun/AltairAppStore/releases/download/v$version/altair-v$version-windows-x64-setup.exe"
$checksum64   = '6b337cde19b6d337d4ab0e6ba52098cae88e2fb330e8499e3798d7a69eeb8dae'

$packageArgs = @{
  packageName    = $packageName
  fileType       = 'EXE'
  url64bit       = $url64
  checksum64     = $checksum64
  checksumType64 = 'sha256'
  silentArgs     = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /ALLUSERS'
  validExitCodes = @(0)
  softwareName   = 'Altair App Store*'
}

Install-ChocolateyPackage @packageArgs
