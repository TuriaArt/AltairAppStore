$ErrorActionPreference = 'Stop'

$packageName  = 'altair-app-store'
$version      = '0.7.1'
$url64        = "https://github.com/dcryptoniun/AltairAppStore/releases/download/v$version/altair-v$version-windows-x64-setup.exe"
$checksum64   = 'd707eb77e76e92eceea68e4d1cb9fae43cf01c448ea209fbfbac8665de8ae18b'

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
