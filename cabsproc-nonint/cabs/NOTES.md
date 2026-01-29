2025-01-09
* AKU decoding systematically 2 minutes offset



## THINGS TO DO

* It would be cool if the "fourier" minute analyzer (find a better name!) could also look at the beginning and ending seconds to cross-check that these are indeed valid minute marks.

* Not sure if it might make sense to examine partial minutes? Leave for later, but provide hook.

1. Put back in routine to merge two adjacent sections (of same kind). This would be very helpful for building larger sections with a higher likelihood of covering multiple minutes.

2. Run the minute picker over the 1Hz sections to hopefully find minutes
   * Optional at this stage: use the minute analyzer to confirm correct picks

3. Optional: Re-examine gaps between 1Hz and 5Hz sections - if minute-information is available for the 1Hz
   section, can use that to confidently fill the gap and make bounding minutes complete.
   * Perhaps even re-examine possibility of analyzing the 5Hz section as a minute - but only after
     surrounding picking is solid.

4. TRANSFER TO MINUTE BUILDER -- this may need significant rework -- especially, think about how overlaps
   may be handled...
   * Alternative: don't internalize everything, but keep last picks in there? hmm...

   * Or simply brute-force overlap and then focus on proper minute merging:
     compare minute to ones already interned by searching them backwards by start or end index.
     If overlap is detected:
     - If it is on the start-second, fudge end/start and insert.
     - If it is a wide overlap, skip the new one... OR compare and replace if better
     - If no overlap, but a gap.. *MAY* try to add a fill-in minute - but this should be last resort,
       as fill in minutes suck.
     - then, decide if minutes can be merged into spans:
       consistency check of presumed merged span should be better than sum of consistency checks of
       individual spans !!! (if this doesn't work, there may be a genuine break in the time series)
     - successive spans are strictly causal - if their final timestamps overlap, there is an issue!

   * Span consistency checker (minute bundler)
     - a sequence of minutes must fit together and form hours/days.
       If hour marks are found, consecutive minutes must fit together like this:
       "..----*^^^^^^^^^^^^^^---------------------------------------------*^^^^^.."
       Or like this:
       "..----*^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^*^^^^^.."
       If BCDs are present, the first 5 digits should match and the last two should count up.
       The latter is a day mark, so again, can consistency check: if BCD present, digits 4,5 must be zero.

       So...minutes work kinda like the earlier segments inside a huge work buffer that collects minutes
       and spans... but we leave the flanks and samples and stuff behind at that stage.

