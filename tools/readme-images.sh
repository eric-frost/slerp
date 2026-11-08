#!/bin/bash
# Makes the pictures README.md shows, in docs/images/: a sheet of thumbnails
# and viewer screenshots, of freely licensed samples from the test corpus
# (tools/fetch-test-assets.ts; tools/assets.jsonc gives each one's licence,
# and the README credits what the pictures show).  Each sample appears once,
# in the sheet or in a screenshot, so the pictures show as many formats as
# they can.
#
# Usage: tools/readme-images.sh [SLERP]   (default local/target/release/slerp)
#
# MetaHumans can't be put in the test corpus, so the sheet's comes from
# local/assets/metahuman/head.dna (its body.dna and Maps/ beside it), or from
# the head.dna METAHUMAN names.
#
# The viewer runs in a private X server (Xvfb) on lavapipe, Mesa's CPU
# Vulkan driver, so no window appears on the desktop; it still takes its
# colours and fonts from the desktop's settings.  Needs Xvfb (xvfb-run),
# Mesa's Vulkan drivers and ImageMagick 7 with WebP.
set -euo pipefail
cd "$(dirname "$0")/.."
SLERP=$(realpath "${1:-local/target/release/slerp}")
METAHUMAN=${METAHUMAN:-local/assets/metahuman/head.dna}
A=local/assets
OUT=docs/images
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$OUT"
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json SLERP_GPU=software
# A fresh state folder: the viewer's defaults (panels shown), no recent files.
export XDG_STATE_HOME="$WORK/state"

# 1. The thumbnail sheet: what a file manager shows of a mixed folder.  Each
#    entry is the sample, the name shown under it and how to draw it: by
#    default the thumbnail; "trim" crops a thumbnail to what it shows, for
#    samples drawn small; "doom" is the view from a Doom map's start instead
#    of the WAD's title picture, in Doom's own 4:3 frame.
SHEET=(
	"$A/blend-extra/demos/asset-demo-bundle-3.0-cube-diorama/cube_diorama/cube_diorama.blend|cube_diorama.blend"
	"$A/autodesk-extra/maya/exporters_yeti_apose/Yeti_Apose.ma|Yeti_Apose.ma"
	"$A/vox/ephtracy/vox/character/chr_knight.vox|chr_knight.vox"
	"$A/splats/hornedlizard.spz|hornedlizard.spz"
	"$A/usd/CarbonFrameBike.usdz|CarbonFrameBike.usdz"
	"$A/textures/ktx-software/ktx2/FlightHelmet_baseColor_blze.ktx2|FlightHelmet.ktx2"
	"$A/hdr/venice_sunset_1k.hdr|venice_sunset.hdr"
	"$A/materials/ambientcg/Bricks097/Bricks097_1K-JPG.mtlx|Bricks097.mtlx"
	"$A/doom/freedoom/freedoom2.wad|freedoom2.wad|doom"
	"$A/volumes/slides/CMU-1-Small-Region.svs|CMU-1-Small-Region.svs"
	"$A/retro-extra/ansi/ansilove-bs-alove.ans|alove.ans"
	"$A/site-extra/kenney-tiny-dungeon/Tiled/sampleMap.tmx|sampleMap.tmx"
	"$A/luts/Matplotlib_cyclic_twilight.cube|twilight.cube"
	"$A/stl/pr2_head_pan_binary.stl|pr2_head_pan.stl"
	"$A/paths-extra/gpxpy/Mojstrovka.gpx|Mojstrovka.gpx"
	"$METAHUMAN|head.dna"
	"$A/editors-extra/dwf/aspose-Tyrannosaurus.dwfx|Tyrannosaurus.dwfx"
	"$A/minecraft-extra/schematic4j/litematica/v5/island.litematic|island.litematic|trim"
	"$A/site-extra/nefertiti-gcode/nefertiti.gcode|nefertiti.gcode"
	"$A/roblox-extra/open-game-eval/village.rbxl|village.rbxl"
)
tiles=()
for entry in "${SHEET[@]}"; do
	IFS='|' read -r file name how <<<"$entry"
	png="$WORK/$(printf '%02d' $((${#tiles[@]} / 3))).png"
	case $how in
		trim)
			"$SLERP" thumbnail 512 "$file" "$WORK/full.png"
			# The bounds of what is drawn, ignoring the faint edge of the shadow.
			bounds=$(magick "$WORK/full.png" -channel A -threshold 6% +channel -format %@ info:)
			magick "$WORK/full.png" -crop "$bounds" +repage "$png" ;;
		doom)
			# MAP01's Player 1 start (-192, -192, facing east) in Slerp's metres:
			# 0.0254 m per unit across, 1.2 times that upward, eyes 41 units up.
			echo '{"part": "MAP01", "fly": {"position": [-4.8768, 1.2497, 4.8768], "yaw": -90, "pitch": 0, "fov": 90}}' \
				>"$WORK/doom.jsonc"
			"$SLERP" render --size 1024 --state "$WORK/doom.jsonc" "$file" "$WORK/full.png"
			magick "$WORK/full.png" -gravity center -crop 1024x768+0+0 +repage "$png" ;;
		*) "$SLERP" thumbnail 256 "$file" "$png" ;;
	esac
	tiles+=(-label "$name" "$png")
done
montage -background '#eff0f1' -fill '#232629' -font DejaVu-Sans -pointsize 15 \
	-geometry 200x200+14+10 -tile 5x "${tiles[@]}" -quality 90 "$OUT/thumbnails.webp"

# 2. Viewer screenshots: open a file, let it settle, save the window.  The
#    samples are copied to /tmp/samples first, since the inspector shows the
#    folder a file is in.  $1 output name, $2 file, $3 side panels (bare,
#    noinspector or panels), $4 view state or "", $5 scripted input before
#    the shot.
SAMPLES=/tmp/samples
rm -rf "$SAMPLES" && mkdir -p "$SAMPLES"
trap 'rm -rf "$WORK" "$SAMPLES"' EXIT
cp -r "$A/site-extra/three/RobotExpressive.glb" "$A/quake/librequake/id1/pak0/maps/lq_e1m1.bsp" \
	"$A/quake/librequake/id1/pak0/maps/lq_e1m1.lit" "$A/volumes/nifti/MNI152_T1_1mm_2009c.nii.gz" \
	"$A/site-extra/polyhaven/chess_set" "$SAMPLES/"
shot() {
	local name=$1 file=$2 panels=$3 state=$4 input=$5 vs=()
	mkdir -p "$XDG_STATE_HOME/slerp"
	case $panels in
		bare) echo '{"hidePanels": true}' ;;
		noinspector) echo '{"hideInspector": true}' ;;
		*) echo '{}' ;;
	esac >"$XDG_STATE_HOME/slerp/viewer.json"
	if [ -n "$state" ]; then
		echo "$state" >"$WORK/$name.jsonc"
		vs=("SLERP_VIEW_STATE=$WORK/$name.jsonc")
	fi
	env "${vs[@]}" SLERP_NO_HANDOFF=1 SLERP_VIEWER_KEEP_ALIVE=0 SLERP_WINDOW_SIZE=1600x900 \
		SLERP_INPUT="wait:20 $input wait:40 shot:$WORK/$name.png ctrl+Q" SLERP_QUIT_AFTER=120 \
		xvfb-run -a -s "-screen 0 1700x1000x24" env -u WAYLAND_DISPLAY "$SLERP" view "$file" >/dev/null 2>&1 || true
	[ -s "$WORK/$name.png" ] || { echo "no screenshot of $file" >&2; exit 1; }
	magick "$WORK/$name.png" -resize 1200x -quality 86 "$OUT/$name.webp"
}
shot viewer-animation "$SAMPLES/RobotExpressive.glb" noinspector \
	'{"clip": "Dance", "time": 1.15, "orbit": {"yaw": 25, "pitch": 8, "fov": 35}}' ""
shot viewer-level "$SAMPLES/lq_e1m1.bsp" bare \
	'{"fly": {"position": [28.6512, 19.7104, 11.9888], "yaw": 45, "pitch": -26, "fov": 75}, "exposure": 1.5}' ""
shot viewer-volume "$SAMPLES/MNI152_T1_1mm_2009c.nii.gz" panels "" "move:0.02,0.98"
shot viewer-contents "$SAMPLES/chess_set/chess_set_1k.gltf" panels "" "clickat:200,96 wait:10 drag:30,5 moveat:107,345 wait:10"
ls -l "$OUT"
