# Builds all REVOLANG brand assets (.png, .ico, wizard-banner.bmp, wizard-small.bmp, docs/assets/revo-logo.png)
# directly from assets\revo-new-logo.png with exterior background removed (transparent ARGB) + auto-crop.
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class RevoLogoProcessor {
    public static Bitmap RemoveOuterBlackBackgroundAndCrop(Bitmap src) {
        int w = src.Width;
        int h = src.Height;
        Bitmap argb = new Bitmap(w, h, PixelFormat.Format32bppArgb);
        using (Graphics g = Graphics.FromImage(argb)) {
            g.DrawImage(src, 0, 0, w, h);
        }

        Rectangle rect = new Rectangle(0, 0, w, h);
        BitmapData data = argb.LockBits(rect, ImageLockMode.ReadWrite, PixelFormat.Format32bppArgb);
        int stride = data.Stride;
        byte[] buf = new byte[stride * h];
        Marshal.Copy(data.Scan0, buf, 0, buf.Length);

        bool[] visited = new bool[w * h];
        Queue<int> q = new Queue<int>();

        Func<int, int, double> lum = (x, y) => {
            int idx = y * stride + x * 4;
            double b = buf[idx];
            double g = buf[idx + 1];
            double r = buf[idx + 2];
            return Math.Max(r, Math.Max(g, b));
        };

        int hardThresh = 26;
        int softThresh = 64;

        Action<int, int> enqueue = (x, y) => {
            int p = y * w + x;
            if (!visited[p] && lum(x, y) <= softThresh) {
                visited[p] = true;
                q.Enqueue(p);
            }
        };

        for (int x = 0; x < w; x++) { enqueue(x, 0); enqueue(x, h - 1); }
        for (int y = 0; y < h; y++) { enqueue(0, y); enqueue(w - 1, y); }

        while (q.Count > 0) {
            int p = q.Dequeue();
            int x = p % w;
            int y = p / w;
            int idx = y * stride + x * 4;
            double v = lum(x, y);

            if (v <= hardThresh) {
                buf[idx + 3] = 0;
                if (x > 0) enqueue(x - 1, y);
                if (x + 1 < w) enqueue(x + 1, y);
                if (y > 0) enqueue(x, y - 1);
                if (y + 1 < h) enqueue(x, y + 1);
            } else {
                // Smooth alpha edge feathering
                double t = (v - hardThresh) / (softThresh - hardThresh);
                if (t < 0) t = 0;
                if (t > 1) t = 1;
                buf[idx + 3] = (byte)Math.Round(255.0 * t);
            }
        }

        // Compute tight bounding box of non-transparent pixels
        int minX = w, minY = h, maxX = -1, maxY = -1;
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                if (buf[y * stride + x * 4 + 3] > 16) {
                    if (x < minX) minX = x;
                    if (x > maxX) maxX = x;
                    if (y < minY) minY = y;
                    if (y > maxY) maxY = y;
                }
            }
        }

        Marshal.Copy(buf, 0, data.Scan0, buf.Length);
        argb.UnlockBits(data);

        if (maxX < minX || maxY < minY) {
            return argb;
        }

        int cw = maxX - minX + 1;
        int ch = maxY - minY + 1;
        int side = Math.Max(cw, ch);
        int pad = (int)Math.Round(side * 0.04);
        int outSide = side + pad * 2;

        Bitmap cropped = new Bitmap(outSide, outSide, PixelFormat.Format32bppArgb);
        using (Graphics g = Graphics.FromImage(cropped)) {
            g.Clear(Color.Transparent);
            g.SmoothingMode = SmoothingMode.HighQuality;
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            int dx = pad + (side - cw) / 2;
            int dy = pad + (side - ch) / 2;
            g.DrawImage(argb, new Rectangle(dx, dy, cw, ch), new Rectangle(minX, minY, cw, ch), GraphicsUnit.Pixel);
        }
        argb.Dispose();
        return cropped;
    }

    public static Bitmap ResizeSquare(Image src, int size) {
        Bitmap bmp = new Bitmap(size, size, PixelFormat.Format32bppArgb);
        using (Graphics g = Graphics.FromImage(bmp)) {
            g.Clear(Color.Transparent);
            g.SmoothingMode = SmoothingMode.HighQuality;
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            g.CompositingQuality = CompositingQuality.HighQuality;
            g.DrawImage(src, 0, 0, size, size);
        }
        return bmp;
    }
}
"@

$Root = Split-Path -Parent $PSScriptRoot
$AssetsDir = Join-Path $Root "assets"
$DocsAssetsDir = Join-Path $Root "docs\assets"
New-Item -ItemType Directory -Force -Path $AssetsDir | Out-Null
New-Item -ItemType Directory -Force -Path $DocsAssetsDir | Out-Null

$SourceLogoPath = Join-Path $AssetsDir "revo-new-logo.png"
if (-not (Test-Path $SourceLogoPath)) {
    throw "Source logo not found at $SourceLogoPath"
}

$raw = [System.Drawing.Bitmap]::FromFile($SourceLogoPath)
$clean = [RevoLogoProcessor]::RemoveOuterBlackBackgroundAndCrop($raw)
$raw.Dispose()

# 1. Save transparent 256x256 PNG logo for IDLE, website, installer, and docs
$logo256 = [RevoLogoProcessor]::ResizeSquare($clean, 256)
$logoPngPath = Join-Path $AssetsDir "revo-logo.png"
$logo256.Save($logoPngPath, [System.Drawing.Imaging.ImageFormat]::Png)
Copy-Item $logoPngPath (Join-Path $DocsAssetsDir "revo-logo.png") -Force

# 2. Multi-resolution transparent .ico (16, 32, 48, 256)
$sizes = @(16, 32, 48, 256)
$pngDataList = @()
foreach ($sz in $sizes) {
    $img = if ($sz -eq 256) { $logo256 } else { [RevoLogoProcessor]::ResizeSquare($clean, $sz) }
    $ms = New-Object System.IO.MemoryStream
    $img.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngDataList += ,($ms.ToArray())
    $ms.Dispose()
    if ($sz -ne 256) { $img.Dispose() }
}
$clean.Dispose()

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

# 3. Inno Setup Obsidian & Gold left banner (164 x 314, 24-bit BMP — transparent logo composited cleanly)
$banner = New-Object System.Drawing.Bitmap(164, 314, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
$gb = [System.Drawing.Graphics]::FromImage($banner)
$gb.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$gb.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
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
$gb.DrawImage($logo256, 22, 42, 120, 120)

$tSf = New-Object System.Drawing.StringFormat
$tSf.Alignment = [System.Drawing.StringAlignment]::Center
$tFont = New-Object System.Drawing.Font("Segoe UI", 16, [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
$sFont = New-Object System.Drawing.Font("Segoe UI", 11, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
$vFont = New-Object System.Drawing.Font("Consolas", 10, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
$whiteBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(245, 240, 228))
$goldTextBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(240, 199, 94))
$mutedBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(140, 134, 120))
$gb.DrawString("REVOLANG", $tFont, $whiteBrush, (New-Object System.Drawing.RectangleF(0, 172, 164, 28)), $tSf)
$gb.DrawString("Code in English.", $sFont, $goldTextBrush, (New-Object System.Drawing.RectangleF(0, 202, 164, 20)), $tSf)
$gb.DrawString("Think in Logic.", $sFont, $goldTextBrush, (New-Object System.Drawing.RectangleF(0, 220, 164, 20)), $tSf)
$gb.DrawString("v0.1.0  |  Setup", $vFont, $mutedBrush, (New-Object System.Drawing.RectangleF(0, 282, 164, 20)), $tSf)
$banner.Save((Join-Path $AssetsDir "wizard-banner.bmp"), [System.Drawing.Imaging.ImageFormat]::Bmp)
$gb.Dispose(); $banner.Dispose(); $bBrush.Dispose(); $goldEdge.Dispose()
$tFont.Dispose(); $sFont.Dispose(); $vFont.Dispose(); $whiteBrush.Dispose(); $goldTextBrush.Dispose(); $mutedBrush.Dispose(); $tSf.Dispose()

# 4. Small top-right header logo (55 x 58, 24-bit BMP — transparent logo composited cleanly on white)
$small = New-Object System.Drawing.Bitmap(55, 58, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
$gs = [System.Drawing.Graphics]::FromImage($small)
$gs.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$gs.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$gs.Clear([System.Drawing.Color]::White)
$gs.DrawImage($logo256, 3, 4, 49, 49)
$small.Save((Join-Path $AssetsDir "wizard-small.bmp"), [System.Drawing.Imaging.ImageFormat]::Bmp)
$gs.Dispose(); $small.Dispose(); $logo256.Dispose()

Write-Output "Generated transparent REVOLANG brand assets from revo-new-logo.png in $AssetsDir"
