# Differences in the time signal for early tapes

From personal communications with Selwyn Sacks and some of his colleagues, as well as a preliminary look at the time signal from two digitized pre-1974 tapes, it was incorrectly understood that the early tapes' time signal *only* differed from the later tapes' time signal by omission of the later added BCD encoded timestamps. It turns out that the differences are larger than that:



* Early tapes have second-markers similar to later tapes, but they are all uniform short pulses.

* Early tapes have minute markers similar to later tapes. However, there seems to be more variation in exact pulse shape and timing of those minute markers between early tapes: specifically, on some tapes the minute markers are offset by -1/4..+3/4 seconds to the corresponding second marker.

* Most (?) early tapes have hour markers consisting of a large amplitude 5Hz signal superimposed on top of the underlying second and minute pulses. Unlike later tapes, for some stations this signal sets in with a short delay to the start of the minute, beginning at the end of the minute's minute marker instead of coinciding with it, but may be running into the following minute's minute marker. *These minute markers appear to absent on tapes from the earliest station TCC!* *Perhaps - need to double-check*

* There is no 4-second sinusoid added to the time signal, ever. Instead..

* A low-amplitude 5Hz signal is added during the first N (?) minutes of every hour for hours not divisible by 12; for hours divisible by 12, i.e. the first hour after midnight and the first hour after noon, this signal is extended to span the entire hour. The amplitude of this signal varies widely between stations: at TCC it is so large that decoding currently fails as it messes up the second pulse detetction algorithm. On CUZ however, it is so small that it is nearly inperceivable unless looking very closely in the time series or in the spectrum. This signal may also not fall exactly onto 5Hz, but can be a bit offset in the spectrum. For example, at CUS it is slighly lower in frequency, perhaps around 4.8-4.9Hz or so, far enough to create a distinct peak in the spectrum, and at an uncertain enough location enough, that even with flattop windowing, an average over a handful of nearby spectral bins may be required to robustly detect it.

* There appear to be no day markers. Instead there are half-day markers. See point above.





---------------------

CUZ
minute  count   signals
0       1       hour marker present
0..=14  15      discriminator signal present



TCC
minute  count   signals
0..=1   2       hour marker present
0..=14  15      discriminator signal present


======================

# 2025-01-22 Issues

TCC hour picker a bit too sensitive, producing too many false positives
- may also need to make hour picker frequency adjustable!?

Span picker needs to merge more agressively, just using minute detections, skipping over junk spans if necessary -- may be final cleanup pass AFTER merger of spans from different chunks!

post-1974 (AKU) tapes now appear to be consistently 2 minutes off ?!!!

