<#
A heat log beside a long run, and its brake. The owner's laptop lost power twice on 2026-12-15 with
the suites running, with no crash code: this writes the temperature to disk every few seconds, so
the last line before a stop says whether heat was the cause.

  pwsh -NoProfile -File tools/test/heat-watch.ps1 -Log f.log [-Every 10] [-StopAt 98] [-TreeOf pid]
       [-Until file]

Each line: UTC time, the processor's thermal zone in C (the counter needs no administrator), its
load in %. With -TreeOf, a minute at or over -StopAt ends that process and its children (one's own
run, never another's) and writes STOPPED. It leaves when -Until exists.
#>
param([Parameter(Mandatory)][string]$Log, [int]$Every = 10, [double]$StopAt = 98, [int]$TreeOf = 0,
      [string]$Until = '')
$hot = 0
while (-not ($Until -and (Test-Path $Until))) {
  $zones = @((Get-Counter '\Thermal Zone Information(*)\High Precision Temperature' -ErrorAction SilentlyContinue).CounterSamples |
    ForEach-Object { $_.CookedValue / 10 - 273.15 } | Where-Object { $_ -gt 0 })
  $load = (Get-Counter '\Processor Information(_Total)\% Processor Utility' -ErrorAction SilentlyContinue).CounterSamples
  $t = if ($zones) { [math]::Round(($zones | Measure-Object -Maximum).Maximum, 1) } else { -1 }
  $u = if ($load) { [math]::Round($load[0].CookedValue) } else { -1 }
  Add-Content -Path $Log -Value ('{0} {1} {2}' -f (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ'), $t.ToString([cultureinfo]::InvariantCulture), $u)
  $hot = if ($t -ge $StopAt) { $hot + $Every } else { 0 }
  if ($TreeOf -and $hot -ge 60) {
    Add-Content -Path $Log -Value ('{0} STOPPED {1} after a minute at {2} C or more' -f (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ'), $TreeOf, $StopAt)
    taskkill /PID $TreeOf /T /F | Out-Null
    break
  }
  Start-Sleep -Seconds $Every
}
