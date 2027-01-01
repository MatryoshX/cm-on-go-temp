# Helpers shared by the verification scripts (verify-cp*.ps1).
#
# Dot-source it at the top of a script, before Set-Location:
#   . (Join-Path $PSScriptRoot 'common.ps1')
#
# Names and comments are English; everything printed for the project owner stays Indonesian.

$script:failed = 0
$script:record = New-Object System.Collections.ArrayList

# Prints one check result and remembers it for Write-Record.
function Report {
    param([bool]$Passed, [string]$Message)
    if ($Passed) {
        $line = '[OK]    {0}' -f $Message
        $color = 'Green'
    } else {
        $line = '[GAGAL] {0}' -f $Message
        $color = 'Red'
        $script:failed++
    }
    Write-Host $line -ForegroundColor $color
    [void]$script:record.Add($line)
}

# Prints a heading for a step that needs the owner's attention.
function Step {
    param([string]$Text)
    Write-Host ''
    Write-Host ('>> ' + $Text) -ForegroundColor Cyan
}

# Reprints every result in one place, for long scripts whose screen was cleared or scrolled.
function Write-Record {
    Write-Host ''
    Write-Host '=============== RINGKASAN ===============' -ForegroundColor Cyan
    foreach ($line in $script:record) {
        $color = if ($line.StartsWith('[GAGAL]')) { 'Red' } else { 'Green' }
        Write-Host $line -ForegroundColor $color
    }
    Write-Host '-----------------------------------------'
}

# Runs a program that needs no typing; returns its exit code and all output (stdout and stderr).
function Capture {
    param([string]$Exe, [string[]]$Arguments)
    $text = & $Exe @Arguments 2>&1 | ForEach-Object { "$_" }
    return [pscustomobject]@{ Code = $LASTEXITCODE; Text = ($text -join "`n") }
}

# The package version in Cargo.toml (call it from the project folder).
function Get-CargoVersion {
    $line = Select-String -Path 'Cargo.toml' -Pattern '^version = "(\d+\.\d+\.\d+)"' | Select-Object -First 1
    if ($null -eq $line) { return '0.0.0' }
    return $line.Matches[0].Groups[1].Value
}

# The names of the DLLs in the import table of a Windows program (PE file). Read here, because
# dumpbin is not on the PATH of a normal PowerShell. Delay-loaded DLLs are not listed.
function Get-PeImports {
    param([string]$Path)
    $bytes = [System.IO.File]::ReadAllBytes((Resolve-Path $Path).Path)
    $pe = [BitConverter]::ToInt32($bytes, 0x3C)
    if ([BitConverter]::ToUInt32($bytes, $pe) -ne 0x4550) { throw "$Path bukan program Windows." }
    $sections = [BitConverter]::ToUInt16($bytes, $pe + 6)
    $optional = $pe + 24
    # The data directories start at a different offset in 64-bit (0x20B) and 32-bit programs.
    $directories = $optional + $(if ([BitConverter]::ToUInt16($bytes, $optional) -eq 0x20B) { 112 } else { 96 })
    $table = $optional + [BitConverter]::ToUInt16($bytes, $pe + 20)

    # Turns an address in the loaded program into a position in the file.
    $toOffset = {
        param($address)
        for ($i = 0; $i -lt $sections; $i++) {
            $header = $table + 40 * $i
            $start = [BitConverter]::ToUInt32($bytes, $header + 12)
            $size = [BitConverter]::ToUInt32($bytes, $header + 16)
            if (($address -ge $start) -and ($address -lt $start + $size)) {
                return [int]($address - $start + [BitConverter]::ToUInt32($bytes, $header + 20))
            }
        }
        throw "$Path rusak: alamat $address di luar semua bagian."
    }

    # Directory 1 is the import table: 20 bytes per DLL, ended by an entry without a name.
    $address = [BitConverter]::ToUInt32($bytes, $directories + 8)
    if ($address -eq 0) { return }
    for ($entry = & $toOffset $address; ; $entry += 20) {
        $name = [BitConverter]::ToUInt32($bytes, $entry + 12)
        if ($name -eq 0) { break }
        $from = & $toOffset $name
        $to = [Array]::IndexOf($bytes, [byte]0, $from)
        [System.Text.Encoding]::ASCII.GetString($bytes, $from, $to - $from)
    }
}

# Sends one raw HTTP request to 127.0.0.1, so the Host and Origin headers can be set freely
# (Invoke-WebRequest does not allow changing Host). Returns the status code (0 on failure) and
# the whole response text.
function Send-Request {
    param([int]$Port, [string]$Method, [string]$Path, [string[]]$Headers = @(), [string]$Body = '')
    $response = ''
    try {
        $client = New-Object System.Net.Sockets.TcpClient('127.0.0.1', $Port)
        try {
            $client.ReceiveTimeout = 15000
            $stream = $client.GetStream()
            $lines = New-Object System.Collections.Generic.List[string]
            $lines.Add("$Method $Path HTTP/1.1")
            foreach ($header in $Headers) { $lines.Add($header) }
            if ($Method -eq 'POST') {
                $lines.Add('Content-Length: ' + [System.Text.Encoding]::UTF8.GetByteCount($Body))
            }
            $lines.Add('Connection: close')
            $request = ($lines -join "`r`n") + "`r`n`r`n" + $Body
            $bytes = [System.Text.Encoding]::UTF8.GetBytes($request)
            $stream.Write($bytes, 0, $bytes.Length)
            $reader = New-Object System.IO.StreamReader($stream, [System.Text.Encoding]::UTF8)
            $response = $reader.ReadToEnd()
        } finally {
            $client.Close()
        }
    } catch {
        return [pscustomobject]@{ Status = 0; Text = '' }
    }
    $status = 0
    if ($response -match '^HTTP/1\.[01] (\d{3})') { $status = [int]$Matches[1] }
    return [pscustomobject]@{ Status = $status; Text = $response }
}

# Starts `cm ui --no-open` in the background and reads the address and session token from its
# output. The caller must stop the process (Stop-Process) when done. Port is 0 if no address
# appeared within 15 seconds.
function Start-UiServer {
    param([string]$Exe, [string]$Vault, [string]$Dir, [string]$ExtraArguments = '')
    $outFile = Join-Path $Dir 'ui-out.txt'
    $errFile = Join-Path $Dir 'ui-err.txt'
    $arguments = '--vault "{0}" ui --no-open {1}' -f $Vault, $ExtraArguments
    $process = Start-Process -FilePath $Exe -ArgumentList $arguments -RedirectStandardOutput $outFile -RedirectStandardError $errFile -PassThru -WindowStyle Hidden
    # Reading the handle keeps the exit code available after the process has ended.
    $null = $process.Handle
    $port = 0
    $token = ''
    for ($i = 0; $i -lt 60; $i++) {
        Start-Sleep -Milliseconds 250
        if ($process.HasExited) { break }
        $text = Get-Content $outFile -Raw -ErrorAction SilentlyContinue
        if ($text -match 'http://127\.0\.0\.1:(\d+)/#([0-9a-f]{64})') {
            $port = [int]$Matches[1]
            $token = $Matches[2]
            break
        }
    }
    return [pscustomobject]@{ Process = $process; Port = $port; Token = $token; OutFile = $outFile }
}
