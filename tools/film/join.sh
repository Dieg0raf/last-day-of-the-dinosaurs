# zsh join.sh <parts folder> <out folder> [quick]: joins the parts from render.cjs and writes the two files the game plays. Needs ffmpeg with AV1; set FFMPEG to its path.
set -e
FF=${FFMPEG:-ffmpeg}
mkdir -p $2; for s in entry contact travel; do for f in $(command ls $1/$s-*.mov | grep -v part.mov | sort); do echo "file '$f'"; done; done > $1/list.txt
C="-colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv -an -movflags +faststart"
if [ "$3" = quick ]; then P=10; else P=${PRESET:-4}; fi
$FF -y -loglevel error -f concat -safe 0 -i $1/list.txt -c:v libsvtav1 -preset $P -crf ${CRF:-24} -maxrate ${RATE:-9500k} -bufsize 19000k -pix_fmt yuv420p10le -svtav1-params tune=0:film-grain=6:film-grain-denoise=0 -g 120 ${=C} $2/impact.mp4 &
$FF -y -loglevel error -f concat -safe 0 -i $1/list.txt -vf scale=1920:1080:flags=lanczos -c:v libx264 -preset slow -crf 20 -maxrate 9000k -bufsize 18000k -pix_fmt yuv420p -profile:v high -level 4.2 -g 120 ${=C} $2/impact-small.mp4 &
wait; command ls -la $2; $FF -hide_banner -i $2/impact.mp4 2>&1 | grep -E "Duration|Stream"; $FF -hide_banner -i $2/impact-small.mp4 2>&1 | grep -E "Duration|Stream"
