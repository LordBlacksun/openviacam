# Make the OpenViacam pictures of the program from the logo (D21).
#
# Source: .github/logo/openviacam-mark.svg (the full mark),
#         .github/logo/openviacam-small.svg (the small mark, for 32 px and less),
#         .github/logo/openviacam-light.svg (the mark and the word).
# Tool:   ImageMagick 7 with its librsvg renderer (magick.exe on the PATH).
# Run:    pwsh tools/branding/make-images.ps1   (from the root of the repository)
#
# The original pictures of Enable Viacam stay. The About box still shows the
# original logo under "Based on Enable Viacam".

$ErrorActionPreference = 'Stop'
$root  = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$logo  = Join-Path $root '.github/logo'
$mark  = Join-Path $logo 'openviacam-mark.svg'
$small = Join-Path $logo 'openviacam-small.svg'
$word  = Join-Path $logo 'openviacam-light.svg'
$res   = Join-Path $root 'src/resources'
$doc   = Join-Path $root 'doc'
$tmp   = Join-Path ([System.IO.Path]::GetTempPath()) ('ov-images-' + [guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null

# Draw an SVG at a large size, then reduce it, for smooth edges.
function Render([string]$svg, [int]$size, [string]$out) {
    magick -background none -density 1152 "rsvg:$svg" -resize "${size}x${size}" `
        -gravity center -extent "${size}x${size}" "PNG32:$out"
}

# 1. The program icon (Windows): the small mark up to 32 px, the full mark above.
$parts = @()
foreach ($s in 16, 20, 24, 32) { $p = Join-Path $tmp "s$s.png"; Render $small $s $p; $parts += $p }
foreach ($s in 40, 48, 64, 96, 128, 256) { $p = Join-Path $tmp "m$s.png"; Render $mark $s $p; $parts += $p }
magick @parts (Join-Path $res 'openviacam.ico')

# 2. The window, tray and options icons (XPM). XPM has no partial transparency,
#    so each pixel is either fully shown or fully clear.
foreach ($pair in @(@('openviacam_mini', 16), @('openviacam_small', 32))) {
    $name = $pair[0]; $s = $pair[1]
    $p = Join-Path $tmp "$name.png"; Render $small $s $p
    $xpm = Join-Path $res "$name.xpm"
    magick $p -channel A -threshold 50% +channel "XPM:$xpm"
    # The code includes the file as a C array; keep the form of the original files.
    $text = (Get-Content $xpm -Raw) -replace 'static char \*\w+\[\]', "static const char *$name[]"
    [System.IO.File]::WriteAllText($xpm, $text.Replace("`r`n", "`n"))
}

# 3. The Linux menu icon (48 px, as the original resources/eviacam.png).
Render $mark 48 (Join-Path $res 'openviacam.png')

# 4. The help pages logo (120 px, as the original doc/help/eviacam.png).
Render $mark 120 (Join-Path $doc 'help/openviacam.png')

# 5. The first page of the wizard (303 x 100 px, as the original doc/eviacam_logo.png).
magick -background none -density 384 "rsvg:$word" -resize 303x100 `
    -gravity center -extent 303x100 "PNG32:$(Join-Path $doc 'openviacam_logo.png')"

Remove-Item $tmp -Recurse -Force
'Done.'
