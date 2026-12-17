# Builds the manual's HTML (xtask manual) and dresses it as the site: web/assets/manual/{en,es}.
# Run from anywhere; needs cargo. The output is committed (site.yml does not build it): run this
# when docs/manual changes, and give a new page its entry in src/pages/learn.rs.
$ErrorActionPreference = "Stop"
$repo = Resolve-Path "$PSScriptRoot\.."
Push-Location $repo
try { cargo run -q -p xtask -- manual } finally { Pop-Location }
if ($LASTEXITCODE) { throw "xtask manual failed" }
# Where cargo builds: one target folder per worktree, often outside it (docs/DEVELOPING.md §4).
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $repo "target" }
$src = Join-Path $target "manual"
# Before the old copy is deleted: without this, a build elsewhere left the site with no manual.
if (-not (Test-Path "$src\en\index.html")) { throw "no manual in $src" }
$out = Join-Path $PSScriptRoot "assets\manual"
if (Test-Path $out) { Get-ChildItem $out -Recurse | Remove-Item -Recurse -Force }
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item "$src\*" $out -Recurse -Force
Copy-Item "$PSScriptRoot\assets\manual.css" "$out\manual.css" -Force
$theme = '<script>(function(){var t=null;try{t=localStorage.getItem("cantus-theme")}catch(e){}if(t!=="light"&&t!=="dark")t=matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light";document.documentElement.setAttribute("data-theme",t)})()</script>'
# Every page of each language (index.html and the pages beside it: stems.html, ai-tools.html…).
foreach ($lang in "en", "es") {
  foreach ($f in Get-ChildItem (Join-Path $out $lang) -Filter *.html) {
    $h = [IO.File]::ReadAllText($f.FullName, [Text.Encoding]::UTF8)
    $h = [regex]::Replace($h, '<style>.*?</style>', "<link rel=`"stylesheet`" href=`"../manual.css`">`n$theme", 'Singleline')
    $back = if ($lang -eq "es") { "Volver al sitio" } else { "Back to the site" }
    # On a page beside the index, the crumb leads back to the index.
    $crumb = if ($f.Name -eq "index.html") { "<span class=`"crumb`">Manual</span>" } else { "<a class=`"crumb`" href=`"index.html`">Manual</a>" }
    $bar = "<header class=`"mbar`"><a class=`"brand`" href=`"../../`"><img src=`"../../logo.svg`" alt=`"`" width=`"64`" height=`"64`">Cantus</a>$crumb<a class=`"back`" href=`"../../`">$back</a></header>"
    $h = $h -replace '<body>', "<body>`n$bar"
    [IO.File]::WriteAllText($f.FullName, $h, (New-Object Text.UTF8Encoding($false)))
  }
}
"manual ready in $out"
