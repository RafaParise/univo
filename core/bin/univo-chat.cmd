@echo off
rem Univo Chat no Windows (09/12/2026): mesma pagina do Linux; precisa do Python no PATH. Fecha: fechar esta janela.
set "AQUI=%~dp0.."
set "PYTHONPATH=%AQUI%;%PYTHONPATH%"
python -m univo chat
