#!/usr/bin/env bash
# instalar.sh - instala o comando `univo` (univo-core) no PC Linux ou no Termux do celular. Idempotente.
#   bash instalar.sh            cria o atalho `univo` (~/.local/bin no PC, $PREFIX/bin no Termux) e constroi o saber offline
#   bash instalar.sh --desfazer tira o atalho (a pasta do projeto, as sessoes e o saber ficam)
# Nada e instalado com pip/pkg: so a biblioteca padrao do Python 3.10+.
set -eu
AQUI=$(cd "$(dirname "$0")" && pwd)
# Termux: na pasta de programas do proprio Termux ($PREFIX/bin): o instalador do kit reescreve o ~/bin (06/12/2026)
case "${PREFIX:-}" in *com.termux*) BIN="$PREFIX/bin" ;; *) BIN="$HOME/.local/bin" ;; esac
if [ "${1:-}" = "--desfazer" ]; then rm -f "$BIN/univo"; echo "atalho removido de $BIN"; exit 0; fi
python3 -c 'import sys, sqlite3; assert sys.version_info >= (3, 10); c = sqlite3.connect(":memory:"); c.execute("create virtual table t using fts5(x)")' \
    || { echo "precisa de Python 3.10+ com SQLite FTS5"; exit 1; }
mkdir -p "$BIN"
case "${PREFIX:-}" in
    # Termux: sem /usr/bin/env (o atalho com "#!/usr/bin/env" da "bad interpreter", code 126, 07/12/2026): um
    # lancador pequeno com o bash do proprio Termux no lugar do link
    *com.termux*) rm -f "$BIN/univo"; printf '#!%s/bin/bash\nexec bash "%s/bin/univo" "$@"\n' "$PREFIX" "$AQUI" > "$BIN/univo"; chmod 755 "$BIN/univo" ;;
    *) ln -sf "$AQUI/bin/univo" "$BIN/univo" ;;
esac
chmod +x "$AQUI/bin/univo" "$AQUI/bin/confirmar-irreversivel.sh"
"$AQUI/bin/univo" saber construir
echo "pronto: digite  univo   (ou  univo status)"
