# Records how Windows orders the desktop and app windows around Show Desktop.
# Prints window classes and process names only, never window titles.
param([string]$Out = "probe")
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force $Out | Out-Null
Add-Type -ReferencedAssemblies System.Windows.Forms, System.Drawing, System.Drawing.Primitives, System.Windows.Forms.Primitives, System.ComponentModel.Primitives, System.Diagnostics.Process, System.Collections, System.Runtime.InteropServices, System.Console, System.Threading, System.Threading.Thread, Microsoft.Win32.Primitives -TypeDefinition @'
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
public static class W {
  [DllImport("user32.dll")] public static extern IntPtr GetTopWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr h, uint c);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetShellWindow();
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr p, IntPtr a, string c, string t);
  [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int hh, uint f);
  [DllImport("user32.dll")] public static extern void keybd_event(byte k, byte s, uint f, IntPtr e);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out int v, int n);
  public static string Cls(IntPtr h){ var s=new StringBuilder(256); GetClassName(h,s,256); return s.ToString(); }
  public static string Dump(IntPtr note){
    var b=new StringBuilder(); int i=0;
    b.AppendLine("  foreground="+Cls(GetForegroundWindow()));
    for(var h=GetTopWindow(IntPtr.Zero); h!=IntPtr.Zero; h=GetWindow(h,2)){
      if(!IsWindowVisible(h)) continue;
      int c; DwmGetWindowAttribute(h,14,out c,4);
      uint pid; GetWindowThreadProcessId(h,out pid); string p="?"; try{p=Process.GetProcessById((int)pid).ProcessName;}catch{}
      bool dv=FindWindowEx(h,IntPtr.Zero,"SHELLDLL_DefView",null)!=IntPtr.Zero;
      b.AppendLine(string.Format("  {0,2} {1}{2} [{3}]{4}{5}{6}{7}",i++,h==note?"NOTE ":"",Cls(h),p,(GetWindowLong(h,-20)&8)!=0?" topmost":"",c!=0?" cloaked":"",IsIconic(h)?" minimised":"",dv?" <-ICONS":""));
    } return b.ToString(); }
  public static void WinD(){ keybd_event(0x5B,0,0,IntPtr.Zero); keybd_event(0x44,0,0,IntPtr.Zero); keybd_event(0x44,0,2,IntPtr.Zero); keybd_event(0x5B,0,2,IntPtr.Zero); }
}
'@
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$v = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion"
"$($v.ProductName) build $($v.CurrentBuild).$($v.UBR) session $([Diagnostics.Process]::GetCurrentProcess().SessionId)"
"explorer running: $([bool](Get-Process explorer -ErrorAction SilentlyContinue))"
$f = New-Object System.Windows.Forms.Form
$f.FormBorderStyle='None'; $f.ShowInTaskbar=$false; $f.StartPosition='Manual'; $f.BackColor='Gold'
$f.SetBounds(400,60,280,280); $f.Show(); $h=$f.Handle
function Pump($s){ $e=(Get-Date).AddSeconds($s); while((Get-Date) -lt $e){ [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 40 } }
$script:n=0
function Snap($t){ Pump 2; "== $t"; [W]::Dump($h)
  try { $r=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds; $b=New-Object Drawing.Bitmap $r.Width,$r.Height
  $g=[Drawing.Graphics]::FromImage($b); $g.CopyFromScreen(0,0,0,0,$b.Size); $script:n++; $b.Save("$PWD/$Out/$($script:n).png") } catch { "  no screenshot: $_" } }
$bottom=[IntPtr]1; $F3=[uint32]0x13
[void][W]::SetWindowPos($h,$bottom,0,0,0,0,$F3); Snap "note at bottom"
Start-Process mspaint -ErrorAction SilentlyContinue; Start-Process notepad; Snap "apps open"
[W]::WinD(); Snap "after Win+D"
$sh=[W]::GetShellWindow()
$prev=[W]::GetWindow($sh,3); "insert just above Progman: $([W]::SetWindowPos($h,$prev,0,0,0,0,$F3))"; Snap "note placed just above Progman, not topmost"
Start-Process charmap; Snap "new app opened while desktop is shown"
[W]::WinD(); Snap "Win+D again"
[W]::WinD(); Snap "Win+D third"
[void][W]::SetWindowPos($h,[IntPtr](-1),0,0,0,0,$F3); Snap "note topmost while desktop is shown"
[W]::WinD(); Snap "Win+D fourth"
