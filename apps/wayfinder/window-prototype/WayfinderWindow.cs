using System;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;

internal static class WayfinderWindow
{
    private const int CaptionColorAttribute = 35;
    private const int CaptionTextColorAttribute = 36;

    [DllImport("dwmapi.dll")]
    private static extern int DwmSetWindowAttribute(IntPtr window, int attribute, ref int value, int size);

    [STAThread]
    private static void Main()
    {
        var app = new Application();
        var workArea = SystemParameters.WorkArea;
        var paper = Color.FromRgb(0xFB, 0xF6, 0xD9);
        var window = new Window
        {
            Title = "Wayfinder",
            Background = new SolidColorBrush(paper),
            Width = Math.Min(1200, workArea.Width * 0.9),
            Height = Math.Min(800, workArea.Height * 0.9),
            MinWidth = Math.Min(640, workArea.Width * 0.9),
            MinHeight = Math.Min(420, workArea.Height * 0.9),
            ResizeMode = ResizeMode.CanResize,
            WindowStartupLocation = WindowStartupLocation.CenterScreen,
        };

        window.SourceInitialized += delegate
        {
            var handle = new WindowInteropHelper(window).Handle;
            // DWM accepts COLORREF values with red in the low byte.
            int captionColor = paper.R | (paper.G << 8) | (paper.B << 16);
            int captionTextColor = 0x202020;
            DwmSetWindowAttribute(handle, CaptionColorAttribute, ref captionColor, sizeof(int));
            DwmSetWindowAttribute(handle, CaptionTextColorAttribute, ref captionTextColor, sizeof(int));
        };

        app.Run(window);
    }
}
