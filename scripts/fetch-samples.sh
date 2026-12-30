#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# fetch-samples.sh — download the real sample files that the tests read when
# they are present (docs/TESTING.md §The sample files). The list is
# tests/samples.tsv: one file per line, pinned by its SHA-256, each with the
# site it comes from, its id there, its tier, its license and its URL.
# Without the files, those tests skip.
#
#   scripts/fetch-samples.sh                     # every file of the normal tier
#   scripts/fetch-samples.sh jpeg                # only those of one format:
#                                                # nef, arw, jpeg, dng or cr3
#   RAW_FILES_LARGE=1 scripts/fetch-samples.sh   # the large tier as well
#
# A file of the "large" tier, such as the 325 MiB ARQ, is skipped with a
# note unless RAW_FILES_LARGE is 1, so a plain run stays at the size CI
# downloads. A format given as the argument limits either run to the files
# of that format; a run without RAW_FILES_LARGE whose every file is in the
# large tier fails, saying so, rather than pass having fetched nothing.
#
# The files go to $RAW_FILES_SAMPLES (relative to the current directory), or
# to raw-samples in the repository when it is unset, a folder that git
# ignores and that cargo clean leaves alone, unlike target; cargo test looks
# in the same place. A file already there whose hash matches is kept, so a
# second run downloads nothing. A download whose hash differs is deleted, and
# the script fails naming the file and both hashes.
#
# A download that a site does not answer is tried four times. The site is then
# taken for unreachable: its other files are not tried, and the script goes on
# with the other site's. It ends with:
#
#   0  every file is there
#   1  a hash or a URL of the list is wrong, or a file cannot be written
#   2  the list or the command line is wrong
#   3  a site could not be reached, and some files are missing
#
# CI goes on after a 3 without the files, and stops at any other failure.
set -euo pipefail

usage() {
	printf 'usage: scripts/fetch-samples.sh [format]\n' >&2
	exit 2
}

[ $# -le 1 ] || usage
only=${1:-}
case "$only" in -*) usage ;; esac

# A relative RAW_FILES_SAMPLES is taken from where the script is run, before
# the cd below; the default is relative to the repository.
dest=${RAW_FILES_SAMPLES:-}
if [ -n "$dest" ] && [ "${dest#/}" = "$dest" ]; then
	dest="$PWD/$dest"
fi

cd "$(dirname "$0")/.."

list=tests/samples.tsv
dest=${dest:-raw-samples}

# The RAW files come from raw.pixls.us and the JPEG files from Wikimedia
# Commons, as the list's source column says, and each site gets its own
# User-Agent. raw.pixls.us gets a browser's: a site that filters bots may
# refuse curl's own. Commons asks a script for one that names it and a way
# to reach its authors, and to go easy on its servers, so the script waits
# a moment before each download from Commons after the first.
browser_agent='Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36'
commons_agent='raw-files-fetch-samples/1.0 (https://github.com/kuolas/raw-files)'
commons_pause=2

# Linux has sha256sum; macOS has shasum.
if command -v sha256sum >/dev/null 2>&1; then
	hasher=(sha256sum)
else
	hasher=(shasum -a 256)
fi

sha256() {
	local out
	out=$("${hasher[@]}" "$1")
	printf '%s\n' "${out%% *}"
}

header=$(head -n 1 "$list")
if [ "$header" != "$(printf 'source\tid\tformat\tfile\ttier\tsha256\tlicense\turl')" ]; then
	printf 'fetch-samples: %s does not start with the expected header line\n' "$list" >&2
	exit 2
fi

mkdir -p "$dest"

# The download in progress, removed if the script stops before it is checked.
part=""
cleanup() {
	if [ -n "$part" ]; then rm -f "$part"; fi
}
trap cleanup EXIT

# Downloads $1 into the file $2, as the agent $3. Returns 3 when the site
# cannot be reached or fails on its side, and 1 for any other failure, such as
# a page that is not there.
download() {
	local answer status=0
	# A stalled download counts as no answer: under 1 KiB/s for a minute.
	answer=$(curl -fsSL --connect-timeout 20 --speed-limit 1024 --speed-time 60 \
		--retry 3 --retry-connrefused --proto '=https' -A "$3" \
		-o "$2" -w '%{http_code}' "$1") || status=$?
	case "$status" in
		0) return 0 ;;
		# No name, no connection, a timeout, no TLS, no answer, a broken one.
		6 | 7 | 28 | 35 | 52 | 55 | 56 | 92) return 3 ;;
		18) return 3 ;; # a download cut short
		22) case "$answer" in 408 | 429 | 5??) return 3 ;; esac ;;
	esac
	return 1
}

matched=0
skipped=0
missing=0
unreachable=' '
from_commons=0
while IFS=$'\t' read -r source id format file tier sha256 license url || [ -n "$source" ]; do
	[ -n "$source" ] || continue
	if [ -n "$only" ] && [ "$format" != "$only" ]; then
		continue
	fi
	matched=$((matched + 1))

	# The name becomes a path under $dest, so it must stay there.
	case "$file" in
		'' | .* | */*)
			printf 'fetch-samples: %s: bad file name "%s" for id %s\n' "$list" "$file" "$id" >&2
			exit 2
			;;
	esac
	case "$tier" in
		normal | large) ;;
		*)
			printf 'fetch-samples: %s: bad tier "%s" for %s; it must be normal or large\n' "$list" "$tier" "$file" >&2
			exit 2
			;;
	esac
	if ! [[ "$sha256" =~ ^[0-9a-f]{64}$ ]] || [ -z "$url" ]; then
		printf 'fetch-samples: %s: line for %s needs a lower-case SHA-256 and a URL\n' "$list" "$file" >&2
		exit 2
	fi
	# The source picks the User-Agent, so the URL must be on its site.
	case "$source" in
		raw.pixls.us) site='https://raw.pixls.us/' agent=$browser_agent ;;
		commons) site='https://upload.wikimedia.org/' agent=$commons_agent ;;
		*)
			printf 'fetch-samples: %s: bad source "%s" for %s; it must be raw.pixls.us or commons\n' "$list" "$source" "$file" >&2
			exit 2
			;;
	esac
	if [ "${url#"$site"}" = "$url" ]; then
		printf 'fetch-samples: %s: the URL of %s is not on %s, its source\n' "$list" "$file" "$site" >&2
		exit 2
	fi

	# A large file is skipped only after its line has been checked, so a bad
	# line fails even when its file is not fetched.
	if [ "$tier" = large ] && [ "${RAW_FILES_LARGE:-}" != 1 ]; then
		printf 'skipped  %s (%s %s, large; RAW_FILES_LARGE=1 fetches it)\n' "$file" "$source" "$id"
		skipped=$((skipped + 1))
		continue
	fi

	target="$dest/$file"
	if [ -f "$target" ] && [ "$(sha256 "$target")" = "$sha256" ]; then
		printf 'kept     %s (%s %s, %s)\n' "$file" "$source" "$id" "$license"
		continue
	fi

	if [ "${unreachable#*" $source "}" != "$unreachable" ]; then
		printf 'missing  %s (%s %s)\n' "$file" "$source" "$id"
		missing=$((missing + 1))
		continue
	fi

	if [ "$source" = commons ]; then
		if [ "$from_commons" -gt 0 ]; then sleep "$commons_pause"; fi
		from_commons=$((from_commons + 1))
	fi
	part=$(mktemp "$dest/.$file.XXXXXX")
	status=0
	download "$url" "$part" "$agent" || status=$?
	if [ "$status" -ne 0 ]; then
		rm -f "$part"
		part=""
		if [ "$status" -ne 3 ]; then
			printf 'fetch-samples: %s: cannot be downloaded from %s\n' "$file" "$url" >&2
			exit 1
		fi
		printf 'fetch-samples: %s cannot be reached; its other files are not tried\n' "$source" >&2
		printf 'missing  %s (%s %s)\n' "$file" "$source" "$id"
		unreachable="$unreachable$source "
		missing=$((missing + 1))
		continue
	fi
	got=$(sha256 "$part")
	if [ "$got" != "$sha256" ]; then
		rm -f "$part"
		part=""
		printf 'fetch-samples: %s: SHA-256 mismatch, download deleted\n' "$file" >&2
		printf '  expected %s\n' "$sha256" >&2
		printf '  got      %s\n' "$got" >&2
		exit 1
	fi
	# mktemp made it readable by its owner only.
	chmod 644 "$part"
	mv -f "$part" "$target"
	part=""
	printf 'fetched  %s (%s %s, %s)\n' "$file" "$source" "$id" "$license"
done < <(tail -n +2 "$list")

if [ "$matched" -eq 0 ]; then
	printf 'fetch-samples: no samples%s in %s\n' "${only:+ of format $only}" "$list" >&2
	exit 2
fi
if [ "$skipped" -eq "$matched" ]; then
	printf 'fetch-samples: nothing fetched: the %d sample(s)%s are all in the large tier; RAW_FILES_LARGE=1 fetches them\n' "$matched" "${only:+ of format $only}" >&2
	exit 2
fi
if [ "$missing" -gt 0 ]; then
	printf 'fetch-samples: %d sample(s) missing, since a site could not be reached; run the script again later\n' "$missing" >&2
	exit 3
fi
