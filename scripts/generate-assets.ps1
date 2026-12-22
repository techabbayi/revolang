# Generates Obsidian Black & Gold "REVO" brand assets (.png, .ico, wizard-banner.bmp, wizard-small.bmp)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$AssetsDir = Join-Path (Split-Path -Parent $PSScriptRoot) "assets"
New-Item -ItemType Directory -Force -Path $AssetsDir | Out-Null

function New-RoundedRectPath([float]$x, [float]$y, [float]$w, [float]$h, [float]$r) {
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = $r * 2
    $path.AddArc($x, $y, $d, $d, 180, 90)
    $path.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $path.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90)
    $path.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
    $path.CloseFigure()
    return $path
}

function Draw-RevoLogo([int]$size) {
    $bmp = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.Clear([System.Drawing.Color]::Transparent)

    $pad = [float]($size * 0.04)
    $boxSize = [float]($size - $pad * 2)
    $radius = [float]($size * 0.22)
    $rect = New-Object System.Drawing.RectangleF($pad, $pad, $boxSize, $boxSize)
    $bgPath = New-RoundedRectPath $pad $pad $boxSize $boxSize $radius

    # Rich Obsidian Black gradient
    $bgBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $rect,
        [System.Drawing.Color]::FromArgb(255, 22, 20, 18),
        [System.Drawing.Color]::FromArgb(255, 7, 7, 9),
        [System.Drawing.Drawing2D.LinearGradientMode]::ForwardDiagonal
    )
    $g.FillPath($bgBrush, $bgPath)

    # Subtle inner metallic gold sheen line at top
    $borderBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $rect,
        [System.Drawing.Color]::FromArgb(255, 245, 210, 107),
        [System.Drawing.Color]::FromArgb(255, 168, 127, 42),
        [System.Drawing.Drawing2D.LinearGradientMode]::ForwardDiagonal
    )
    $penWidth = [math]::Max(1.6, $size * 0.05)
    $borderPen = New-Object System.Drawing.Pen($borderBrush, $penWidth)
    $g.DrawPath($borderPen, $bgPath)

    # Draw crisp "REVO" wordmark in metallic gold (fits cleanly even at 16px/32px)
    $sf = New-Object System.Drawing.StringFormat
    $sf.Alignment = [System.Drawing.StringAlignment]::Center
    $sf.LineAlignment = [System.Drawing.StringAlignment]::Center
    $sf.FormatFlags = [System.Drawing.StringFormatFlags]::NoWrap

    $fontSize = [float]($size * 0.27)
    $revoFont = New-Object System.Drawing.Font("Segoe UI", $fontSize, [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
    $goldBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $rect,
        [System.Drawing.Color]::FromArgb(255, 250, 224, 138),
        [System.Drawing.Color]::FromArgb(255, 201, 155, 50),
        [System.Drawing.Drawing2D.LinearGradientMode]::Vertical
    )

    if ($size -ge 48) {
        # Add subtle gold divider bars above and below REVO for crisp premium emblem
        $barPen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(190, 212, 175, 55), [math]::Max(1.2, $size * 0.018))
        $g.DrawLine($barPen, [float]($size * 0.24), [float]($size * 0.28), [float]($size * 0.76), [float]($size * 0.28))
        $g.DrawLine($barPen, [float]($size * 0.24), [float]($size * 0.72), [float]($size * 0.76), [float]($size * 0.72))
        $barPen.Dispose()
    }

    $textRect = New-Object System.Drawing.RectangleF([float]($size * 0.04), [float]($size * 0.02), [float]($size * 0.92), [float]($size * 0.96))
    $g.DrawString("REVO", $revoFont, $goldBrush, $textRect, $sf)

    $bgBrush.Dispose(); $borderBrush.Dispose(); $borderPen.Dispose()
    $revoFont.Dispose(); $goldBrush.Dispose()
    $sf.Dispose(); $bgPath.Dispose(); $g.Dispose()
    return $bmp
}

# 1. Save 256x256 PNG logo
$logo256 = Draw-RevoLogo 256
$logo256.Save((Join-Path $AssetsDir "revo-logo.png"), [System.Drawing.Imaging.ImageFormat]::Png)

# 2. Multi-resolution .ico (16, 32, 48, 256)
$sizes = @(16, 32, 48, 256)
$pngDataList = @()
foreach ($sz in $sizes) {
    $img = if ($sz -eq 256) { $logo256 } else { Draw-RevoLogo $sz }
    $ms = New-Object System.IO.MemoryStream
    $img.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngDataList += ,($ms.ToArray())
    $ms.Dispose()
    if ($sz -ne 256) { $img.Dispose() }
}

$icoPath = Join-Path $AssetsDir "revo.ico"
$fs = [System.IO.File]::Open($icoPath, [System.IO.FileMode]::Create)
$bw = New-Object System.IO.BinaryWriter($fs)
$bw.Write([uint16]0)
$bw.Write([uint16]1)
$bw.Write([uint16]$sizes.Count)

$offset = 6 + (16 * $sizes.Count)
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $sz = $sizes[$i]
    $data = $pngDataList[$i]
    $dim = if ($sz -eq 256) { [byte]0 } else { [byte]$sz }
    $bw.Write($dim)
    $bw.Write($dim)
    $bw.Write([byte]0)
    $bw.Write([byte]0)
    $bw.Write([uint16]1)
    $bw.Write([uint16]32)
    $bw.Write([uint32]$data.Length)
    $bw.Write([uint32]$offset)
    $offset += $data.Length
}
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $bw.Write($pngDataList[$i])
}
$bw.Close(); $fs.Close()

# 3. Inno Setup Obsidian & Gold left banner (164 x 314, 24-bit BMP)
$banner = New-Object System.Drawing.Bitmap(164, 314, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
$gb = [System.Drawing.Graphics]::FromImage($banner)
$gb.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$gb.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
$bRect = New-Object System.Drawing.Rectangle(0, 0, 164, 314)
$bBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
    $bRect,
    [System.Drawing.Color]::FromArgb(18, 17, 15),
    [System.Drawing.Color]::FromArgb(8, 8, 10),
    [System.Drawing.Drawing2D.LinearGradientMode]::Vertical
)
$gb.FillRectangle($bBrush, $bRect)
$goldEdge = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(212, 175, 55), 2)
$gb.DrawLine($goldEdge, 163, 0, 163, 314)
$gb.DrawImage($logo256, 30, 46, 104, 104)

$tSf = New-Object System.Drawing.StringFormat
$tSf.Alignment = [System.Drawing.StringAlignment]::Center
$tFont = New-Object System.Drawing.Font("Segoe UI", 16, [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
$sFont = New-Object System.Drawing.Font("Segoe UI", 11, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
$vFont = New-Object System.Drawing.Font("Consolas", 10, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
$whiteBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(245, 240, 228))
$goldTextBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(240, 199, 94))
$mutedBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(140, 134, 120))
$gb.DrawString("REVOLANG", $tFont, $whiteBrush, (New-Object System.Drawing.RectangleF(0, 164, 164, 28)), $tSf)
$gb.DrawString("Code in English.", $sFont, $goldTextBrush, (New-Object System.Drawing.RectangleF(0, 196, 164, 20)), $tSf)
$gb.DrawString("Think in Logic.", $sFont, $goldTextBrush, (New-Object System.Drawing.RectangleF(0, 214, 164, 20)), $tSf)
$gb.DrawString("v0.1.0  |  Setup", $vFont, $mutedBrush, (New-Object System.Drawing.RectangleF(0, 282, 164, 20)), $tSf)
$banner.Save((Join-Path $AssetsDir "wizard-banner.bmp"), [System.Drawing.Imaging.ImageFormat]::Bmp)
$gb.Dispose(); $banner.Dispose(); $bBrush.Dispose(); $goldEdge.Dispose()
$tFont.Dispose(); $sFont.Dispose(); $vFont.Dispose(); $whiteBrush.Dispose(); $goldTextBrush.Dispose(); $mutedBrush.Dispose(); $tSf.Dispose()

# 4. Small top-right header logo (55 x 58, 24-bit BMP)
$small = New-Object System.Drawing.Bitmap(55, 58, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
$gs = [System.Drawing.Graphics]::FromImage($small)
$gs.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$gs.Clear([System.Drawing.Color]::White)
$gs.DrawImage($logo256, 3, 4, 49, 49)
$small.Save((Join-Path $AssetsDir "wizard-small.bmp"), [System.Drawing.Imaging.ImageFormat]::Bmp)
$gs.Dispose(); $small.Dispose(); $logo256.Dispose()

Write-Output "Generated Obsidian & Gold REVO logo assets in $AssetsDir"
