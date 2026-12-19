# Smoke test for the current x86_64 debug kernel and Windows QEMU.
$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '../..')
try {
    # Use the kernel build profile that links the current page-aligned segments.
    cargo rustc -- -C debuginfo=2
    if ($LASTEXITCODE) { throw 'Kernel build failed' }
    cargo build --manifest-path tools/bootloader/Cargo.toml --target x86_64-unknown-uefi
    if ($LASTEXITCODE) { throw 'EFI build failed' }
    $kernel = 'target/x86_64-unknown-none/debug/Sleek'
    $esp = 'target/esp'
    New-Item -ItemType Directory -Force "$esp/EFI/BOOT" | Out-Null
    Copy-Item $kernel "$esp/sleek.elf"
    Copy-Item tools/bootloader/target/x86_64-unknown-uefi/debug/bootloader.efi "$esp/EFI/BOOT/BOOTX64.EFI"

    # Locate the pause inside kernel_entry, excluding the separate panic loop.
    $disassembly = llvm-objdump -d $kernel
    $entry = (($disassembly -join [char]10) -split '<kernel_entry>:',2)[1] -split '\n\n',2
    $loop = [regex]::Match($entry[0], '(?m)^([a-f0-9]+):.*\bpause\b')
    if (!$loop.Success) { throw 'Expected a spin loop in kernel_entry' }
    $qemu = (Get-Command qemu-system-x86_64).Source
    $code = Join-Path (Split-Path $qemu) 'share/edk2-x86_64-code.fd'
    $trace = "target/boot-$PID.log"
    $start = [System.Diagnostics.ProcessStartInfo]::new($qemu)
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    foreach ($arg in @(
        '-machine','q35','-accel','tcg','-m','256M','-net','none','-no-reboot',
        '-display','none','-serial',"file:target/serial-$PID.log",
        '-drive',"if=pflash,unit=0,format=raw,readonly=on,file=$code",
        '-device','uefi-vars-x64','-device','qemu-xhci',
        '-blockdev',"driver=vvfat,dir=$esp,node-name=esp,read-only=on",
        '-device','usb-storage,drive=esp',
        '-d','in_asm','-dfilter','0xffffffff80000000+0x2000000','-D',$trace
    )) { $start.ArgumentList.Add($arg) }
    $start.WorkingDirectory = (Get-Location).Path
    $vm = [System.Diagnostics.Process]::Start($start)
    try {
        $deadline = [datetime]::UtcNow.AddSeconds(20)
        while (!$vm.WaitForExit(250) -and [datetime]::UtcNow -lt $deadline) {
            if ((Test-Path $trace) -and (Select-String -Path $trace -Pattern ("^0x"+$loop.Groups[1].Value+":") -Quiet)) {
                Write-Host "Sleek reached kernel_entry spin loop at 0x$($loop.Groups[1].Value)"
                return
            }
        }
        throw "Kernel spin loop not reached. Check $trace and target/serial-$PID.log"
    } finally {
        if (!$vm.HasExited) { $vm.Kill() }
        $vm.WaitForExit()
        $vm.Dispose()
    }
} finally {
    Pop-Location
}
