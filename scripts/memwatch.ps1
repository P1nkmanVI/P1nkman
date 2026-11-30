$os = Get-CimInstance Win32_OperatingSystem
$p = Get-Process victory -ErrorAction SilentlyContinue
if ($p) {
    '{0} | priv {1:N2} GiB | WS {2:N2} GiB | availRAM {3:N2} GiB' -f (Get-Date -Format HH:mm:ss), ($p.PrivateMemorySize64/1GB), ($p.WorkingSet64/1GB), ($os.FreePhysicalMemory/1MB)
} else {
    'victory not running | availRAM {0:N2} GiB' -f ($os.FreePhysicalMemory/1MB)
}
