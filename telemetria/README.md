<h1 align="center">univo-telemetria — tudo medido, nada exposto</h1>

<p align="center">
  Um coletor <b>leve e invisível</b>, escrito em Rust, que mede o PC, o celular e a rede de casa<br>
  e entrega os números às IAs do Rafael (os dois <b>Univo</b>), sem nunca guardar o que é pessoal.
</p>

<p align="center">
  <a href="docs/DESENHO.md"><b>Como funciona</b></a>
  &nbsp;·&nbsp; <a href="docs/FORTIGATE-E-SERVIDOR.md">FortiGate e servidor</a>
  &nbsp;·&nbsp; <a href="memoria/ESTADO.md">Estado atual</a>
</p>

---

## O que é

As IAs só dão bons conselhos sobre o computador e o celular quando sabem o que está acontecendo neles. O
univo-telemetria é quem observa: a cada minuto ele anota números (CPU, memória, temperatura, rede...) num banco
SQLite local e escreve resumos curtos que os dois Univo leem.

Custa quase nada: **0,03 % de CPU e uns 7,5 MB de memória** em média, medidos pelo próprio coletor.

## O que ele mede

| | |
|---|---|
| 🖥️ **PC** | CPU, memória, GPU, disco, rede por adaptador, USB e hub, serviços, scripts da área de trabalho e dos projetos |
| 📱 **Galaxy A12** (pelo `adb`, só leitura) | Bateria, temperaturas, sensores, rotação, toques por app (numa grade, sem texto), redes, controles e teclados ligados, Bluetooth |
| 🌐 **FortiGate da bancada** | Cada porta, DMZ, sessões e DHCP, lidos do registro do univo-sync |
| 🔗 **Ligação PC ⇄ celular** | Por onde o celular está (cabo, DMZ, rede local, hotspot/Bluetooth ou Tailscale), quedas e quanto tempo levou para voltar |
| 🔘 **App Botões** | Brilho mínimo, lanterna e brilho que o sistema mudou e o app desfez |

## Privacidade (regra que nunca se quebra)

- Só **números e nomes** de processo, pacote, serviço ou script.
- **Nunca:** título de janela, endereço de site, texto digitado, argumentos de comando, MAC, IP, nome de rede Wi-Fi,
  número de série, nome de aparelho, conteúdo de tela ou **dado de aluno**.
- O celular é só lido (comandos de leitura numa lista fechada); o coletor não guarda senha do FortiGate.

## Compilar e instalar (Windows)

```powershell
cargo build --release      # toolchain stable-x86_64-pc-windows-gnullvm + llvm-mingw (.cargo/config.toml)
cargo test --release       # use UNIVO_TEL_DIR numa pasta temporária para não tocar no banco real
```

Para trocar a versão instalada, crie o arquivo `%LOCALAPPDATA%\univo-telemetria\PARAR`, espere o coletor sair, copie
`univo-tel.exe` e `univo-tel-bg.exe` de `target\release` para `%LOCALAPPDATA%\univo-telemetria\bin`, apague o `PARAR`
e rode `Start-ScheduledTask Univo-Telemetria`. Para ver como está: `univo-tel status` e `univo-tel resumo`.

## Organização

| Pasta | O que tem |
|---|---|
| `src/` | O coletor: PC, Android, FortiGate, banco, resumo e as regras de privacidade |
| `src/bin/` | `univo-tel` (comandos) e `univo-tel-bg` (o coletor em segundo plano, sem janela) |
| `docs/` | O desenho completo e o plano do FortiGate e do servidor |
| `memoria/ESTADO.md` | Onde o trabalho parou e o próximo passo |

Projeto pessoal do professor Rafael Parise. Repositório privado por enquanto.
