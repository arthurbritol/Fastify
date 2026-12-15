$ErrorActionPreference = 'Stop'
$clock = [Diagnostics.Stopwatch]::StartNew()
$app = Start-Process .\Fastify.exe -ArgumentList '--smoke' -PassThru
if (!$app.WaitForExit(45000)) {
  Stop-Process -Id $app.Id
  throw "A janela não respondeu"
}
if ($app.ExitCode -ne 0 -or !(Test-Path native.png)) { throw "Falha de renderização $($app.ExitCode)" }
Write-Host "Render and capture ms = $($clock.ElapsedMilliseconds)"
$clock.Restart()
$app = Start-Process .\Fastify.exe -PassThru
try {
  for ($i = 0; $i -lt 150; $i++) {
    $app.Refresh()
    if ($app.HasExited) { throw 'O player encerrou' }
    if ($app.MainWindowTitle -eq 'Fastify') { break }
    Start-Sleep -Milliseconds 100
  }
  if ($app.MainWindowTitle -ne 'Fastify') { throw 'Janela não encontrada' }
  Write-Host "Window title observed ms = $($clock.ElapsedMilliseconds)"
  Start-Sleep -Seconds 5
  $app.Refresh()
  if (!$app.Responding) { throw 'Janela sem resposta' }
  Write-Host "Native idle resident = $($app.WorkingSet64) private = $($app.PrivateMemorySize64)"
  if (Get-CimInstance Win32_Process -Filter "ParentProcessId=$($app.Id) AND Name='msedgewebview2.exe'") { throw 'WebView2 iniciado' }
} finally {
  if (!$app.HasExited) { Stop-Process -Id $app.Id }
}
