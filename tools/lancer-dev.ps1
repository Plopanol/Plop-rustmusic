[CmdletBinding()]
param([Parameter(ValueFromRemainingArguments)] [string[]] $Arguments)

$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    & cargo run --locked --bin Plop-Music @(if ($Arguments) { '--' } ) @Arguments
    if ($LASTEXITCODE -ne 0) { throw 'Le lancement en mode développement a échoué.' }
}
finally { Pop-Location }
