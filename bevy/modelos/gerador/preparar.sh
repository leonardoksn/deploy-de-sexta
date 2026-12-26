#!/bin/sh
# Baixa o que construir.sh usa, confere cada arquivo e instala o MPFB numa pasta só deste projeto.
# Sem sudo e sem conta. Pede curl, unzip e o Blender 5.3. As origens e licenças estão em ../FONTES.md.
set -eu
export MODELOS_CACHE="${MODELOS_CACHE:-$HOME/.cache/deploy-de-sexta-modelos}"
export BLENDER_USER_RESOURCES="$MODELOS_CACHE/blender"
mkdir -p "$MODELOS_CACHE/baixados" "$MODELOS_CACHE/dados" "$BLENDER_USER_RESOURCES"
cd "$MODELOS_CACHE"
baixar() {
	conferir() { echo "$2  baixados/$1" | sha256sum -c --quiet - 2> /dev/null; }
	conferir "$1" "$2" || curl -fL --retry 3 -o "baixados/$1" "$3"
	conferir "$1" "$2" || { echo "baixados/$1 não é o arquivo esperado" >&2; exit 1; }
}
mpfb=c075b3e9b94b8e5556a5f03f4653602d02ea306de08126e8f55ed6dee28a2dad
baixar mpfb.zip $mpfb "https://extensions.blender.org/download/sha256:$mpfb/add-on-mpfb-v2.0.18.zip" &
um=$!
site=https://files.makehumancommunity.org
baixar makehuman_system_assets.zip b542127a8e25547c7c29c19f2d1d2adb9a664c80396ecd694095dbc8028a0107 \
	$site/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip &
dois=$!
baixar suits01.zip 2b1d8676f3863b188e9eea98c1d8f234543d54c440e791d92b819f8ee1861f19 $site/asset_packs/suits01/suits01_cc0.zip
baixar faceunits01.zip d113107bd7eb59f3af4df6fc0ec29bfcc593f496d0b336aec14f086a80ce7146 $site/functional/faceunits01.zip
wait $um
wait $dois
for pacote in makehuman_system_assets suits01 faceunits01; do
	unzip -qo "baixados/$pacote.zip" -d "dados/$pacote"
done
blender --command extension install-file -r user_default -e baixados/mpfb.zip
echo "Pronto. Agora: ./construir.sh"
