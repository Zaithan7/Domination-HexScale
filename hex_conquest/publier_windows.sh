#!/bin/bash
# Compile l'exe Windows et le publie dans un VRAI dossier Windows :
#   %USERPROFILE%\Jeux\Domination HexScale\
# Lance depuis le dossier WSL (\\wsl.localhost\...), Windows prend l'exe pour un fichier
# reseau inconnu et affiche « Avertissement de securite ». Depuis un dossier Windows, non.
#
# - tes reglages (reglages.toml) et tes stats (mes_parties*.csv) ne sont jamais ecrases ;
# - la 1re fois, ils sont repris depuis ../Build/Domination_HexScale/config/ ;
# - un raccourci « Domination HexScale » est (re)cree sur le Bureau ;
# - ../Build/Domination_HexScale/ est aussi mis a jour (pour faire le zip d'une release).
set -euo pipefail
cd "$(dirname "$0")"

cargo build --release --target x86_64-pc-windows-gnu
EXE=target/x86_64-pc-windows-gnu/release/domination_hexscale.exe

PROFIL=$(wslpath "$(cmd.exe /c 'echo %USERPROFILE%' 2>/dev/null | tr -d '\r')")
DEST="$PROFIL/Jeux/Domination HexScale"
ANCIEN=../Build/Domination_HexScale

mkdir -p "$DEST/config"
cp "$EXE" "$DEST/Domination_HexScale.exe"
cp config/config.toml "$DEST/config/config.toml"
for f in reglages.toml mes_parties.csv mes_parties_suivi.csv; do
    if [ ! -e "$DEST/config/$f" ] && [ -e "$ANCIEN/config/$f" ]; then
        cp "$ANCIEN/config/$f" "$DEST/config/$f"
        echo "repris : $f"
    fi
done

mkdir -p "$ANCIEN/config"
cp "$EXE" "$ANCIEN/Domination_HexScale.exe"
cp config/config.toml "$ANCIEN/config/config.toml"

# raccourci sur le Bureau (l'icone vient de l'exe)
WEXE=$(wslpath -w "$DEST/Domination_HexScale.exe")
WDIR=$(wslpath -w "$DEST")
powershell.exe -NoProfile -Command "
\$bureau = [Environment]::GetFolderPath('Desktop')
\$r = (New-Object -ComObject WScript.Shell).CreateShortcut(\"\$bureau\\Domination HexScale.lnk\")
\$r.TargetPath = '$WEXE'
\$r.WorkingDirectory = '$WDIR'
\$r.IconLocation = '$WEXE,0'
\$r.Description = 'Domination HexScale - un jeu de Zaithan'
\$r.Save()
" >/dev/null
echo "publie dans : $WDIR"
echo "raccourci   : Bureau\\Domination HexScale"
