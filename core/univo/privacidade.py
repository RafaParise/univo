"""Oculta dado pessoal e segredo antes de gravar sessao ou saber (mesmas regras do aulas.py do univo-windows)."""
import re

REGRAS = [
    re.compile(r"(?i)\b(senha|password|passwd|token|api[_-]?key|secret|bearer)\b\s*[:=]\s*\S{6,}"),
    re.compile(r"\b(sk-|sk-or-|nvapi-|gsk_|hf_|ghp_|gho_|github_pat_|tskey-|AIza)[A-Za-z0-9_\-.]{12,}"),
    re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----"),
    re.compile(r"[\w.+-]+@[\w-]+\.[\w.]+"),
    re.compile(r"\b\d{3}\.\d{3}\.\d{3}-\d{2}\b"),
    re.compile(r"(?i)\b(cpf|rg)\b\s*(n[º°o.]*)?\s*[:=-]?\s*[\dxX][\d.\-/xX ]{6,16}[\dxX]\b"),
    re.compile(r"\b\d{2}\.\d{3}\.\d{3}-[\dxX]\b"),
    re.compile(r"\b\d{11}\b"),
    re.compile(r"(\(\d{2}\)|\b\d{2})\s?9\d{4}-?\d{4}\b"),
    re.compile(r"\b9\d{4}-\d{4}\b"),
    re.compile(r"\b\d{3,6}(\\?\|\d{3,6}){2,}\b"),
]
# dado REAL de aluno (numero de RA, linha de planilha com nota); citar a regra "nunca abrir MAPAO" nao conta
ALUNO = re.compile(r"(?i)\bRA\s*[:=]?\s*\d{6,}|\baluno\b[^\n]{0,40}\bnota\s*[:=]\s*\d")


def ocultar(texto):
    texto = texto or ""
    for regra in REGRAS:
        texto = regra.sub("[OCULTO]", texto)
    return texto


def tem_dado_de_aluno(texto):
    return bool(ALUNO.search(texto or ""))
