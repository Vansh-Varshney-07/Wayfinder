[CmdletBinding()]
param()

# Rasterize Wayfinder's SVG sprite into the coverage mask embedded by egui.
# Run with Windows PowerShell in STA mode when editing preview-icons.svg.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationCore, WindowsBase
$assets = Join-Path $PSScriptRoot '../apps/wayfinder/desktop/assets'
[xml] $sprite = Get-Content -LiteralPath (Join-Path $assets 'preview-icons.svg') -Raw
$white = [Windows.Media.Brushes]::White

function Render-Element($element, $fill, $pen, $draw) {
    if ($element.HasAttribute('fill')) {
        $fill = if ($element.fill -eq 'none') { $null } else { $white }
    }
    if ($element.HasAttribute('stroke')) {
        $pen = if ($element.stroke -eq 'none') { $null } else {
            $width = 1.0
            if ($element.HasAttribute('stroke-width')) { $width = [double] $element.'stroke-width' }
            $stroke = [Windows.Media.Pen]::new($white, $width)
            $stroke.StartLineCap = 'Round'
            $stroke.EndLineCap = 'Round'
            $stroke.LineJoin = 'Round'
            $stroke
        }
    }
    if ($pen -and $element.HasAttribute('stroke-dasharray')) {
        $pen = $pen.Clone()
        $values = [double[]] @($element.'stroke-dasharray'.Split(' ') | ForEach-Object { [double] $_ / $pen.Thickness })
        $pen.DashStyle = [Windows.Media.DashStyle]::new($values, 0)
    }
    $hasOpacity = $element.HasAttribute('opacity')
    if ($hasOpacity) { $draw.PushOpacity([double] $element.opacity) }
    $hasTransform = $element.HasAttribute('transform')
    if ($hasTransform) {
        $transform = [regex]::Match($element.transform, '^translate\(([\d.]+) ([\d.]+)\) scale\(([\d.]+)(?: ([\d.]+))?\)$')
        if (!$transform.Success) { throw "Unsupported transform '$($element.transform)'" }
        $scaleX = [double] $transform.Groups[3].Value
        $scaleY = if ($transform.Groups[4].Success) { [double] $transform.Groups[4].Value } else { $scaleX }
        $group = [Windows.Media.TransformGroup]::new()
        $group.Children.Add([Windows.Media.ScaleTransform]::new($scaleX, $scaleY))
        $group.Children.Add([Windows.Media.TranslateTransform]::new([double] $transform.Groups[1].Value, [double] $transform.Groups[2].Value))
        $draw.PushTransform($group)
    }
    switch ($element.LocalName) {
        'g' {
            foreach ($child in $element.ChildNodes) { Render-Element $child $fill $pen $draw }
        }
        'path' { $draw.DrawGeometry($fill, $pen, [Windows.Media.Geometry]::Parse($element.d)) }
        'circle' { $draw.DrawEllipse($fill, $pen, [Windows.Point]::new([double] $element.cx, [double] $element.cy), [double] $element.r, [double] $element.r) }
        'rect' { $draw.DrawRoundedRectangle($fill, $pen, [Windows.Rect]::new([double] $element.x, [double] $element.y, [double] $element.width, [double] $element.height), [double] $element.rx, [double] $element.rx) }
        default { throw "Unsupported SVG element '$($element.LocalName)'" }
    }
    if ($hasTransform) { $draw.Pop() }
    if ($hasOpacity) { $draw.Pop() }
}

$visual = [Windows.Media.DrawingVisual]::new()
$draw = $visual.RenderOpen()
foreach ($element in $sprite.DocumentElement.ChildNodes) {
    Render-Element $element $white $null $draw
}
$draw.Close()
$size = 512
$bitmap = [Windows.Media.Imaging.RenderTargetBitmap]::new($size, $size, 96, 96, [Windows.Media.PixelFormats]::Pbgra32)
$bitmap.Render($visual)
[byte[]] $pixels = [byte[]]::new($size * $size * 4)
$bitmap.CopyPixels($pixels, $size * 4, 0)
[byte[]] $mask = [byte[]]::new($size * $size)
for ($index = 0; $index -lt $mask.Length; $index++) { $mask[$index] = $pixels[$index * 4 + 3] }
[IO.File]::WriteAllBytes((Join-Path $assets 'preview-icons.mask'), $mask)
