# Copies the Obsidian docs folder into the repo and regenerates AGENTS.md.
# Source of truth: the Obsidian vault. Never edit docs/ or AGENTS.md in the repo by hand.
param(
    [string]$Source = 'C:\Projeler\MUSTAFA\Projeler\Lonca\docs',
    [switch]$AllowDelete
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$target = Join-Path $repoRoot 'docs'
$agentsNotePath = Join-Path $Source 'agents.md'

if (-not (Test-Path $agentsNotePath)) { throw "agents.md not found in: $Source" }
if (-not (Get-ChildItem -LiteralPath $Source -Filter *.md | Where-Object { $_.Name -ne 'agents.md' })) { throw "Source folder has no documents: $Source" }

# Without git there is no way back, so never delete there.
git -C $repoRoot rev-parse --is-inside-work-tree | Out-Null
if ($LASTEXITCODE -ne 0) { throw "Not a git repository: $repoRoot" }

# Do not overwrite hand edits that are not committed yet (before the first commit everything is generated).
git -C $repoRoot rev-parse -q --verify HEAD | Out-Null
$dirty = if ($LASTEXITCODE -eq 0) { git -C $repoRoot status --porcelain -- docs AGENTS.md }
if ($dirty) { throw "docs/ or AGENTS.md has uncommitted changes. Commit or discard them first." }

# The AGENTS.md block is the last fenced block of agents.md ('.' matches the Turkish letters).
$agentsNote = Get-Content -Raw -Encoding UTF8 $agentsNotePath
$match = [regex]::Match($agentsNote, '(?s)## Dosya i.eri.i\s*```markdown\r?\n(.*)\r?\n```\s*$')
if (-not $match.Success) { throw 'AGENTS.md block not found in agents.md' }

# Files that exist only in the repo would be lost. -AllowDelete is for files removed from the vault on purpose.
if ((Test-Path $target) -and -not $AllowDelete) {
    $repoOnly = Get-ChildItem -LiteralPath $target -Recurse -File -Force |
        ForEach-Object { $_.FullName.Substring($target.Length + 1) } |
        Where-Object { -not (Test-Path -LiteralPath (Join-Path $Source $_)) }
    if ($repoOnly) { throw "These files exist only in the repo docs/ folder: $($repoOnly -join ', ')" }
}

if (Test-Path $target) { Remove-Item -Recurse -Force $target }
Copy-Item -Recurse $Source $target

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText((Join-Path $repoRoot 'AGENTS.md'), $match.Groups[1].Value + "`n", $utf8NoBom)

Write-Host "Synced docs to $target and regenerated AGENTS.md"
