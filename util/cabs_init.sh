# This script may be used to set up environment variables to efficiently
# work with CABS Tape Digitization Project data.
#
# To automatically run this upon shell startup, first set CABS_HOME to
# your CABS project home folder, then source this script by adding the line
#
# . ${CABS_HOME}/code/cabs_init.sh
#
# to your .bashrc or equivalent shell startup script.
#
# If you wish to use a different layout of your project directory, make
# a local copy of this script and edit as appropriate.

export CABS_DATA="$CABS_HOME/data"
export CABS_METADATA="$CABS_HOME/cabs-metadata"
export CABS_CODE="$CABS_HOME/cabs-code"

export PATH="$CABS_CODE/util:$PATH"

export QMERGE="$CABS_CODE/tools/qmerge/qmerge"
export MSEED2SAC="$CABS_CODE/tools/mseed2sac/mseed2sac"
export TAUP="/opt/homebrew/bin/taup"

