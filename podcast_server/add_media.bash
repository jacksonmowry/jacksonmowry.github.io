#!/usr/bin/env bash
set -euo pipefail

url="${1}"

dir="$(mktemp -d)"

trap cleanup 1 2 3 6

cleanup() {
	rm -rf "${dir}"
	exit
}

# audio quality 0-10, 0 best
yt-dlp \
	-x \
	--audio-format mp3 \
	--audio-quality 5 \
	--write-description \
	--sponsorblock-remove all \
	-o "${dir}/%(title)s-%(uploader)s.%(ext)s" \
	--restrict-filenames "${url}" || exit 1

title=$(ls "${dir}"/*.mp3)
title_wo_ext="${title%.*}"
title_final="${title_wo_ext##*/}"
description=$(cat "${dir}"/*.description)
path="./media/${title}.mp3"
byte_length="$(stat -c "%s" "${dir}"/*.mp3)"
mime_type="$(xdg-mime query filetype "${dir}"/*.mp3)"
guid="$(uuidgen -r)"
publish_date="$(date --rfc-2822)"
length_seconds="$(ffprobe -show_entries format=duration -of default=noprint_wrappers=1:nokey=1 "${dir}"/*.mp3 2>/dev/null | awk '{printf("%d", $1)}')"
cp "${dir}"/*.mp3 media/

sqlite3 \
	db.db \
	"insert into media (title, description, path, byte_length, mime_type, guid, publish_date, length_seconds, downloads) values ('${title_final}', '${description}', '${path}', ${byte_length}, '${mime_type}', '${guid}', '${publish_date}', ${length_seconds}, 0)"
