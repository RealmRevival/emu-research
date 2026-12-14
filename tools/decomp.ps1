# Static analysis of a local fixture in a disposable project.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$InputFile,
    [Parameter(Mandatory)][string]$Output,
    [Parameter(Mandatory)][string[]]$Addresses,
    [string]$Workspace = (Join-Path ([IO.Path]::GetTempPath()) 'emu-research')
)
$ErrorActionPreference = 'Stop'
if (!$env:GHIDRA_INSTALL_DIR -or !$env:JAVA_HOME) { throw 'Set GHIDRA_INSTALL_DIR and JAVA_HOME first.' }
$runner = Join-Path $env:GHIDRA_INSTALL_DIR 'support/analyzeHeadless.bat'
if (!(Test-Path -LiteralPath $runner -PathType Leaf)) { throw 'Ghidra headless runner missing.' }
$source = (Resolve-Path -LiteralPath $InputFile).Path
$out = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
if (Test-Path -LiteralPath $out) { throw 'Choose a new output file.' }
foreach ($value in $Addresses) {
    if ($value -notmatch '^(0x)?[0-9a-f]{1,16}$') { throw 'Expected hexadecimal addresses.' }
}
$work = [IO.Directory]::CreateDirectory($Workspace).FullName
$name = 'Fixture' + [guid]::NewGuid().ToString('N')
$log = Join-Path $work "$name.log"
& $runner $work $name -import $source -noanalysis -scriptPath (Join-Path $PSScriptRoot 'ghidra') -postScript FocusedDecompile.java $out @Addresses -deleteProject *> $log
if ($LASTEXITCODE -ne 0 -or !(Test-Path -LiteralPath $out -PathType Leaf)) { throw "Analysis failed. See $log" }
$lines = Get-Content -LiteralPath $out -Encoding UTF8
if (@($lines | Select-String '^// REQUEST ').Count -ne $Addresses.Count) { throw "Incomplete output. See $log" }
$lines
