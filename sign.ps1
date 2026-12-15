$ErrorActionPreference = 'Stop'
# Ephemeral Authenticode key. Never add the certificate to a trusted root store.
$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject 'CN=Fastify (self-signed build)' -CertStoreLocation Cert:\CurrentUser\My -KeyAlgorithm RSA -KeyLength 3072 -HashAlgorithm SHA256 -KeyExportPolicy NonExportable -NotAfter (Get-Date).AddYears(1)
try {
  $tool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" | Sort-Object FullName -Descending | Select-Object -First 1
  if (!$tool) { throw 'SignTool ausente' }
  & $tool.FullName sign /s My /sha1 $cert.Thumbprint /fd SHA256 Fastify.exe
  if ($LASTEXITCODE -ne 0) { throw 'Falha ao assinar' }
  $sig = Get-AuthenticodeSignature .\Fastify.exe
  if ($sig.SignerCertificate.Thumbprint -ne $cert.Thumbprint -or $sig.Status -in 'HashMismatch','NotSigned') { throw 'Assinatura ausente ou inválida' }
  Write-Host "Authenticode self-signed: $($sig.Status) $($cert.Thumbprint)"
} finally {
  Remove-Item -LiteralPath $cert.PSPath -DeleteKey
}
