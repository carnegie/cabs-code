# README

Earthquake quality test (eqqt) is a tool to quickly check the quality of a seismogram
based on cataloged earthquake data. It first reads an earthquake catalog file and a
"timeline" (data coverage) file, to merge these two data sets into time spans where
strong earthquakes should show up in the data set under investigation. It then generates
a shell script for producing SAC formatted seismogram cuts for each such time span, fully
annotating them with origin and predicted (TauP) body phase arrival times. Obviously this
tool is not meant for use with realtime data, but for historical data or data collected
from non-telemetered sites.

# Usage

eqqt <station code> <rawspans.csv file> <earthquake catalog>
Output is written to stdout and should be redirected into a script file.

