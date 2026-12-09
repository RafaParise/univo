# Ferramentas do univo-windows. Cada uma: uso e desfazer no topo; simulacao sem flag; teste em tests/.

- pc.py: a mao no PC (status, abrir, procurar, apps, instalar, volume, energia, lembretes, limpar-temp e operar janelas pela UI Automation). tests/test_pc.py (44).
- projetos.py: o especialista de todos os projetos (lista, indexar, buscar, ler, mapa, limites, rodar, trabalhar, copias, entregar). tests/test_projetos.py (16).
- contas.py: a prestacao de contas ao Claude Code (coletar Hermes/OpenCode/Qwen do celular, pendentes, ver, revisar, licoes, boletim). O gancho SessionStart do Claude Code roda `resumo --coletar`. tests/test_contas.py (6).
- memoria.py: a memoria local que aprende (buscar, ler, topicos, lembrar, esquecer, atualizar, status). tests/test_memoria.py (12).

Testes (no WSL, com o pytest da casa-mae): wsl -e bash -lc "cd /mnt/c/Projetos/univo-windows && PYTHONPATH='/mnt/c/Android Embeeded/diagnostico/pytest-lib' python3 -m pytest -q -p no:cacheprovider tests/"
