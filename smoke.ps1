$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public class NativeWindow {
 [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window, IntPtr dc, uint flags);
 [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr h, uint msg, IntPtr key, IntPtr data);
}
'@
$app = Start-Process .\Fastify.exe -ArgumentList '--local' -PassThru
try {
  for ($i = 0; $i -lt 40; $i++) {
    Start-Sleep -Milliseconds 250
    $app.Refresh()
    if ($app.HasExited) { throw 'Fastify encerrou durante a inicialização' }
    if ($app.MainWindowTitle -eq 'Fastify') { break }
  }
  if ($app.MainWindowTitle -ne 'Fastify') { throw 'Janela nativa não encontrada' }
  $window = $app.MainWindowHandle
  Start-Sleep -Seconds 5
  $app.Refresh()
  if (!$app.Responding) { throw 'Janela sem resposta' }
  Write-Host "Local idle working set bytes = $($app.WorkingSet64)"
  if (Get-CimInstance Win32_Process -Filter "ParentProcessId=$($app.Id) AND Name='msedgewebview2.exe'") { throw 'WebView2 ativo no modo local' }
  foreach ($name in 'violeta','mar','sol') {
    $bmp = New-Object Drawing.Bitmap 700,410
    $graphics = [Drawing.Graphics]::FromImage($bmp)
    $dc = $graphics.GetHdc()
    try {
      if (![NativeWindow]::PrintWindow($window,$dc,1)) { throw 'Falha ao capturar a janela' }
    } finally {
      $graphics.ReleaseHdc($dc)
      $graphics.Dispose()
    }
    if ($bmp.GetPixel(5,5).ToArgb() -eq $bmp.GetPixel(370,320).ToArgb()) { throw 'Interface em branco' }
    $bmp.Save("$PWD/$name.png",[Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    [void][NativeWindow]::SendMessage($window,256,84,0)
    Start-Sleep -Milliseconds 300
  }
  if ((Get-FileHash *.png | Select-Object -ExpandProperty Hash -Unique).Count -lt 3) { throw 'O tema não mudou' }
} finally {
  if (!$app.HasExited) { Stop-Process -Id $app.Id }
}
