# Instala o univo-windows no Hermes deste PC (personalidade, skill, bloqueios do irreversivel).
# Uso:  pwsh -NoProfile -File instalar.ps1            (mostra o que faria; nada muda)
#       pwsh -NoProfile -File instalar.ps1 -Aplicar   (instala, guardando copia de tudo antes)
#       pwsh -NoProfile -File instalar.ps1 -Desfazer  (volta a ultima copia do SOUL.md e do config.yaml e tira a skill)
# Analogia: e a troca de uniforme do funcionario. O Hermes continua o mesmo por dentro (modelos, ferramentas, memoria);
# muda o cracha (SOUL.md), o manual do posto (skill univo-windows) e a lista do que ele nao pode tocar (approvals.deny).
param([switch]$Aplicar, [switch]$Desfazer)
$ErrorActionPreference = 'Stop'
$H = Join-Path $env:LOCALAPPDATA 'hermes'
$P = $PSScriptRoot
$soul = Join-Path $H 'SOUL.md'
$cfg = Join-Path $H 'config.yaml'
$skillDe = Join-Path $P 'hermes\skills\univo-windows'
$skillPara = Join-Path $H 'skills\univo-windows'
$pluginDe = Join-Path $P 'hermes\plugins\univo-status'
$pluginPara = Join-Path $H 'plugins\univo-status'
$skinDe = Join-Path $P 'hermes\skins\univo.yaml'
$skinPara = Join-Path $H 'skins\univo.yaml'
$marca = (Get-Date).ToString('yyyyMMdd-HHmmss')
if (-not (Test-Path $cfg)) { throw "Hermes nao encontrado em $H" }

# Bloqueios novos (o Hermes compara o comando com cada padrao; '?' casa qualquer caractere, '*' qualquer trecho).
$novos = @(
    '*format-volume*', '*clear-disk*', '*initialize-disk*', '*diskpart*', '*bcdedit*', '*cipher /w*', '*cipher.exe /w*',
    '*vssadmin*delete*', 'format *', '*format.com*', '*winget uninstall*', '*uninstall-package*', '*remove-appxpackage*',
    '*set-mppreference*', '*add-mppreference*', 'shutdown*', '*shutdown.exe*', '*restart-computer*', '*stop-computer*',
    '*clear-recyclebin*', '*mapao_*', '*auth.json*', '*vault?*', '*takeown*', '*icacls*', '*schtasks*/delete*univo-windows*',
    # 07/11/2026: o Univo trabalha nos projetos pela copia dele; publicar, montar e desfazer historico continuam do Claude
    '*git*push*', '*git*reset --hard*', '*git*clean -*f*', '*worktree remove*', '*worktree prune*', '*sincronizar.bat*',
    '*publicar.py*--aplicar*', '*montar_android*', '*montar_versao_alunos*', '*rodada_final*'
)

if ($Desfazer) {
    $s = Get-ChildItem $H -Filter 'SOUL.md.bak-Univo-*' | Sort-Object Name | Select-Object -Last 1
    $c = Get-ChildItem $H -Filter 'config.yaml.bak-Univo-*' | Sort-Object Name | Select-Object -Last 1
    if ($s) { Copy-Item $s.FullName $soul -Force; Write-Host "SOUL.md devolvido de $($s.Name)" }
    if ($c) { Copy-Item $c.FullName $cfg -Force; Write-Host "config.yaml devolvido de $($c.Name)" }
    if (Test-Path $skillPara) { Move-Item $skillPara (Join-Path $env:TEMP "univo-windows-skill-$marca") ; Write-Host 'skill univo-windows retirada (copia na pasta TEMP)' }
    if (Test-Path $pluginPara) { Move-Item $pluginPara (Join-Path $env:TEMP "univo-status-plugin-$marca"); Write-Host 'plugin univo-status retirado (copia na pasta TEMP)' }
    if (Test-Path $skinPara) { Move-Item $skinPara (Join-Path $env:TEMP "univo-skin-$marca.yaml"); Write-Host 'skin univo retirada (copia na pasta TEMP)' }
    exit 0
}

$linhas = Get-Content $cfg
$ini = ($linhas | Select-String -Pattern '^approvals:').LineNumber
$d = ($linhas | Select-String -Pattern '^  deny:').LineNumber | Where-Object { $_ -gt $ini } | Select-Object -First 1
if (-not $d) { throw 'nao achei approvals.deny no config.yaml' }
$k = $d
while ($k -lt $linhas.Count -and ($linhas[$k] -match '^\s+- ' -or $linhas[$k] -match '^\s+#')) { $k++ }
$existentes = $linhas[$d..($k - 1)] | ForEach-Object { ($_ -replace "^\s+- '?", '' -replace "'\s*$", '').ToLower() }
$faltam = $novos | Where-Object { $existentes -notcontains $_.ToLower() }

# 17/11/2026: a persona do Univo tem fonte unica na casa-mae; SOUL.md fora de sincronia com o celular nao se instala.
$persona = 'C:\Android Embeeded\scripts\persona.py'
if (Test-Path $persona) {
    & python $persona conferir --soul (Join-Path $P 'hermes\SOUL.md')
    if ($LASTEXITCODE -ne 0) { throw "persona do SOUL.md diferente da fonte unica: rode  python `"$persona`" sincronizar  e de novo este instalador" }
} else { Write-Host "  (casa-mae ausente: persona nao conferida)" }
# 18/11/2026: mensagens de status (spinner) com catalogo e logica unicos na casa-mae; copia fora de sincronia nao se instala.
$statusSync = 'C:\Android Embeeded\scripts\status_sync.py'
if (Test-Path $statusSync) {
    & python $statusSync conferir --windows $P
    if ($LASTEXITCODE -ne 0) { throw "frases de status diferentes da fonte unica: rode  python `"$statusSync`" sincronizar  e de novo este instalador" }
} else { Write-Host "  (casa-mae ausente: frases de status nao conferidas)" }

Write-Host "Hermes: $H"
Write-Host "  SOUL.md: troca pela personalidade univo-windows ($((Get-Item (Join-Path $P 'hermes\SOUL.md')).Length) bytes)"
Write-Host "  skill univo-windows: copia para $skillPara"
Write-Host "  status: plugin univo-status em $pluginPara, skin univo em $skinPara (display.skin: univo, plugins.enabled)"
Write-Host "  bloqueios novos: $($faltam.Count) de $($novos.Count) (os outros ja existiam)"
if (-not $Aplicar) { Write-Host 'Simulacao. Para instalar: -Aplicar'; exit 0 }

Copy-Item $soul "$soul.bak-Univo-$marca"
Copy-Item $cfg "$cfg.bak-Univo-$marca"
Copy-Item (Join-Path $P 'hermes\SOUL.md') $soul -Force
if (Test-Path $skillPara) { Move-Item $skillPara (Join-Path $env:TEMP "univo-windows-skill-velha-$marca") }
Copy-Item $skillDe $skillPara -Recurse
if ($faltam) {
    $add = @("    # --- acrescentadas pelo Claude Code em $((Get-Date).ToString('dd/MM/yyyy')): univo-windows, o irreversivel do Windows ---") +
           ($faltam | ForEach-Object { "    - '$_'" })
    $novo = $linhas[0..($k - 1)] + $add + $linhas[$k..($linhas.Count - 1)]
    [IO.File]::WriteAllLines($cfg, $novo, (New-Object Text.UTF8Encoding $false))
}
# Status (spinner): plugin + skin e as 2 linhas do config.yaml (display.skin e plugins.enabled), sem mexer no resto
if (Test-Path $pluginPara) { Move-Item $pluginPara (Join-Path $env:TEMP "univo-status-plugin-velho-$marca") }
New-Item -ItemType Directory -Force (Split-Path $pluginPara) | Out-Null
Copy-Item $pluginDe $pluginPara -Recurse
Get-ChildItem $pluginPara -Recurse -Directory -Filter '__pycache__' | Remove-Item -Recurse -Force
New-Item -ItemType Directory -Force (Split-Path $skinPara) | Out-Null
Copy-Item $skinDe $skinPara -Force
$c = [Collections.Generic.List[string]](Get-Content $cfg)
$iD = $c.IndexOf('display:')
if ($iD -lt 0) { throw 'nao achei display: no config.yaml' }
$j = $iD + 1; $iS = -1
while ($j -lt $c.Count -and $c[$j] -match '^\s') { if ($c[$j] -match '^  skin: ') { $iS = $j }; $j++ }
if ($iS -ge 0) { $c[$iS] = '  skin: univo' } else { $c.Insert($iD + 1, '  skin: univo') }
$iP = $c.IndexOf('plugins:')
$iE = if ($iP -ge 0) { $c.IndexOf('  enabled:', $iP) } else { -1 }
if ($iE -lt 0) { throw 'nao achei plugins.enabled no config.yaml' }
$j = $iE + 1; $tem = $false
while ($j -lt $c.Count -and $c[$j] -match '^    - ') { if ($c[$j] -eq '    - univo-status') { $tem = $true }; $j++ }
if (-not $tem) { $c.Insert($iE + 1, '    - univo-status') }
[IO.File]::WriteAllLines($cfg, $c, (New-Object Text.UTF8Encoding $false))
# Confere lendo de volta
$ok = (Get-Content $soul -Raw) -match 'UNIVO WINDOWS'
$ok2 = Test-Path (Join-Path $skillPara 'SKILL.md')
$ok3 = ($faltam | Where-Object { -not (Select-String -Path $cfg -SimpleMatch "'$_'" -Quiet) }).Count -eq 0
$ok4 = (Test-Path (Join-Path $pluginPara '__init__.py')) -and (Test-Path $skinPara) -and
       (Select-String -Path $cfg -Pattern '^  skin: univo$' -Quiet) -and (Select-String -Path $cfg -Pattern '^    - univo-status$' -Quiet)
Write-Host ("SOUL.md {0} | skill {1} | bloqueios {2} | status {3}" -f ($(if ($ok) { 'ok' } else { 'FALHOU' }), $(if ($ok2) { 'ok' } else { 'FALHOU' }), $(if ($ok3) { 'ok' } else { 'FALHOU' }), $(if ($ok4) { 'ok' } else { 'FALHOU' })))
Write-Host "Copias: SOUL.md.bak-Univo-$marca e config.yaml.bak-Univo-$marca em $H. Desfazer: -Desfazer"
