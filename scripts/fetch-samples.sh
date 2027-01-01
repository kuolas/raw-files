#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# fetch-samples.sh — download the real sample files that the tests read when
# they are present (docs/TESTING.md §The sample files). The list is
# tests/samples.tsv: one file per line, pinned by its SHA-256, each with the
# site it comes from, its id there, its tier, its license, its URL and
# its mirror, the file's URL on RawDB, or - when it has none. Without the
# files, those tests skip.
#
#   scripts/fetch-samples.sh                     # every file of the normal tier
#   scripts/fetch-samples.sh jpeg                # only those of one format:
#                                                # nef, arw, jpeg, dng, cr3
#                                                # or cr2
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
# taken for unreachable, and its other files are not tried. The same holds for
# a site that asks for a wait of more than two minutes. A file with a
# mirror in the list comes from there instead, checked by the same hash. The
# script goes on with the other sites' files. It ends with:
#
#   0  every file is there
#   1  a hash, or a URL that is not a mirror, is wrong, or a file cannot be
#      written
#   2  the list or the command line is wrong
#   3  a site could not be reached, and some files are missing: they have no
#      mirror, or it failed too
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
# Commons, as the list's source column says. A RAW file may come from RawDB
# too, as its source or as its mirror. Sets what a download from the site $1
# needs: the start of its URLs, the User-Agent, and the least seconds from
# the start of one download to the start of the next. Fails for a site it
# does not know.
site_of() {
	pause=0
	case "$1" in
		raw.pixls.us)
			site='https://raw.pixls.us/'
			# A browser's: a site that filters bots may refuse curl's own.
			agent='Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36'
			;;
		commons)
			site='https://upload.wikimedia.org/'
			# Commons asks a script for a User-Agent that names it and a way
			# to reach its authors, and to go easy on its servers.
			agent='raw-files-fetch-samples/1.0 (https://github.com/kuolas/raw-files)'
			pause=2
			;;
		rawdb)
			site='https://rawdb.dnglab.org/api/download/'
			# RawDB limits how many downloads an address may start: about 20
			# in ten minutes on 30 December 2026. Past that it answers 429 with
			# the time to wait, usually longer than download waits. The run then
			# goes on without its other files, and a later run gets more.
			agent='fetch-samples/1.0'
			pause=2
			;;
		*) return 1 ;;
	esac
}

# Linux has sha256sum; macOS has shasum.
if command -v sha256sum >/dev/null 2>&1; then
	hasher=(sha256sum)
else
	hasher=(shasum -a 256)
fi

sha256() {
	local out
	out=$("${hasher[@]}" "$1") || return 1
	printf '%s\n' "${out%% *}"
}

header=$(head -n 1 "$list")
if [ "$header" != "$(printf 'source\tid\tformat\tfile\ttier\tsha256\tlicense\turl\tmirror')" ]; then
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
# cannot be reached or fails on its side, 2 when the file cannot be written
# here, and 1 for any other failure, such as a page that is not there. A site
# may ask for a wait before the next try. No try starts more than two minutes
# after the first, so that a wait cannot hold up a run for long.
download() {
	local answer status=0
	# A stalled download counts as no answer: under 1 KiB/s for a minute.
	answer=$(curl -fsSL --connect-timeout 20 --speed-limit 1024 --speed-time 60 \
		--retry 3 --retry-max-time 120 --retry-connrefused --proto '=https' -A "$3" \
		-o "$2" -w '%{http_code}' "$1") || status=$?
	case "$status" in
		# curl ends with 0 when a site asks for a longer wait than it may take,
		# so the site's answer is read too.
		0) case "$answer" in 2??) return 0 ;; 408 | 429 | 5??) return 3 ;; esac ;;
		# No name, no connection, a timeout, no TLS, no answer, a broken one.
		6 | 7 | 28 | 35 | 52 | 55 | 56 | 92) return 3 ;;
		18) return 3 ;; # a download cut short
		23) return 2 ;; # a full disk, or a folder that cannot be written
		22) case "$answer" in 408 | 429 | 5??) return 3 ;; esac ;;
	esac
	return 1
}

# Downloads the file $file from the site $1, at the URL $2, checks its hash
# and puts it in place. Returns 3 when the site cannot be reached, now or
# earlier in this run, 2 when the file cannot be written here, and 1 for any
# other failure. It reports each. It is called where set -e does not hold, so
# each step checks its own failure.
unreachable=' '
last_site='' last_start=0
fetch() {
	local got wait status=0
	case "$unreachable" in *" $1 "*) return 3 ;; esac
	site_of "$1" || return 1
	if [ "$1" = "$last_site" ]; then
		wait=$((last_start + pause - SECONDS))
		if [ "$wait" -gt 0 ]; then sleep "$wait"; fi
	fi
	last_site=$1 last_start=$SECONDS
	part=$(mktemp "$dest/.$file.XXXXXX") || return 2
	download "$2" "$part" "$agent" || status=$?
	if [ "$status" -eq 3 ]; then
		printf 'fetch-samples: %s does not answer or gives no more files now; its other files are not tried\n' "$1" >&2
		unreachable="$unreachable$1 "
	elif [ "$status" -eq 2 ]; then
		printf 'fetch-samples: %s: cannot be written to %s\n' "$file" "$dest" >&2
	elif [ "$status" -ne 0 ]; then
		printf 'fetch-samples: %s: cannot be downloaded from %s\n' "$file" "$2" >&2
	else
		got=$(sha256 "$part") || got='no hash'
		if [ "$got" != "$sha256" ]; then
			printf 'fetch-samples: %s: SHA-256 mismatch, download from %s deleted\n' "$file" "$1" >&2
			printf '  expected %s\n' "$sha256" >&2
			printf '  got      %s\n' "$got" >&2
			status=1
		# mktemp made it readable by its owner only.
		elif chmod 644 "$part" && mv -f "$part" "$target"; then
			part=""
			return 0
		else
			status=2
		fi
	fi
	rm -f "$part"
	part=""
	return "$status"
}

matched=0
skipped=0
missing=0
while IFS=$'\t' read -r source id format file tier sha256 license url mirror || [ -n "$source" ]; do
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
	if ! site_of "$source"; then
		printf 'fetch-samples: %s: bad source "%s" for %s; it must be raw.pixls.us, rawdb or commons\n' "$list" "$source" "$file" >&2
		exit 2
	fi
	if [ "${url#"$site"}" = "$url" ]; then
		printf 'fetch-samples: %s: the URL of %s is not on %s, its source\n' "$list" "$file" "$site" >&2
		exit 2
	fi
	site_of rawdb
	if [ "$mirror" != - ] && [ "${mirror#"$site"}" = "$mirror" ]; then
		printf 'fetch-samples: %s: the mirror of %s must be - or a URL on %s\n' "$list" "$file" "$site" >&2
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

	status=0
	from="$source $id"
	fetch "$source" "$url" || status=$?
	# The mirror stands in for a site that does not answer, never for a wrong
	# line of the list. If it fails on RawDB's side too, the file is only
	# missing: RawDB can rename a folder, and that must not stop a run that
	# passes while the first site answers. A file that cannot be written here
	# stops the run, as it does from the first site.
	if [ "$status" -eq 3 ] && [ "$mirror" != - ]; then
		status=0
		from="rawdb, for $source $id"
		fetch rawdb "$mirror" || status=$?
		if [ "$status" -eq 1 ]; then status=3; fi
	fi
	case "$status" in
		0) printf 'fetched  %s (%s, %s)\n' "$file" "$from" "$license" ;;
		3)
			printf 'missing  %s (%s %s)\n' "$file" "$source" "$id"
			missing=$((missing + 1))
			;;
		*) exit 1 ;;
	esac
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
	printf 'fetch-samples: %d sample(s) missing, since a site did not give them; run the script again later\n' "$missing" >&2
	exit 3
fi
