#!/bin/sh
# OpenViacam: stop at the first step that fails. Before, a failed step (for
# example autopoint with a gettext that is too old) went on with no message,
# and configure failed later for an unclear reason.
set -e
touch config.rpath
# OpenViacam (A8): install the gettext files of the version in configure.ac
# (AM_GNU_GETTEXT_VERSION) in po/ and m4/, then read the macros from m4/.
# Current gettext does not put its macros in the aclocal folder.
autopoint --force
aclocal -I m4
autoconf
autoheader
libtoolize --automake --force --copy
automake -a -c

