# The draft narration of a short with Windows' own voices (System.Speech, offline, free):
# one WAV a line and a durations file, so a take can be paced and cut before the real voice
# (ElevenLabs, after the owner's OK) replaces it line for line.
#
#   pwsh -NoProfile -File tools/video/shorts/voice/say.ps1 -Lines tools/video/shorts/voice/shido.json `
#        -Lang es -Out F:/projects/video-work/shorts/shido-es/voice
#
# Writes <Out>/<nn>-<key>.wav (48 kHz 16-bit mono) and <Out>/voice.json:
# { "voice": ..., "lines": [ { "key", "file", "seconds", "text" } ] }.
param(
    [Parameter(Mandatory = $true)][string]$Lines,
    [Parameter(Mandatory = $true)][ValidateSet("es", "en")][string]$Lang,
    [Parameter(Mandatory = $true)][string]$Out,
    [int]$Rate = 1
)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Speech
$want = if ($Lang -eq "es") { "es-MX", "es-ES" } else { "en-US", "en-GB" }
$synth = New-Object System.Speech.Synthesis.SpeechSynthesizer
$voice = $null
foreach ($c in $want) {
    $voice = $synth.GetInstalledVoices() | Where-Object { $_.Enabled -and $_.VoiceInfo.Culture.Name -eq $c } | Select-Object -First 1
    if ($voice) { break }
}
if (-not $voice) { throw "no Windows voice for $Lang" }
$synth.SelectVoice($voice.VoiceInfo.Name)
$synth.Rate = $Rate
New-Item -ItemType Directory -Force $Out | Out-Null
$script = Get-Content -Raw -Encoding utf8 $Lines | ConvertFrom-Json
$fmt = New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(48000, [System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen, [System.Speech.AudioFormat.AudioChannel]::Mono)
$done = @()
$n = 0
foreach ($l in $script.lines) {
    $n++
    $text = $l.$Lang
    $file = Join-Path $Out ("{0:d2}-{1}.wav" -f $n, $l.key)
    $synth.SetOutputToWaveFile($file, $fmt)
    $synth.Speak($text)
    $synth.SetOutputToNull()
    $bytes = (Get-Item $file).Length - 44
    $done += [ordered]@{ key = $l.key; file = (Split-Path -Leaf $file); seconds = [math]::Round($bytes / 96000.0, 3); text = $text }
}
$synth.Dispose()
[ordered]@{ voice = $voice.VoiceInfo.Name; lang = $Lang; lines = $done } | ConvertTo-Json -Depth 4 | Set-Content -Encoding utf8 (Join-Path $Out "voice.json")
Write-Output ("{0}: {1} lines -> {2}" -f $voice.VoiceInfo.Name, $done.Count, $Out)
