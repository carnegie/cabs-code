

* Separate grading of internal minute, hour, and day picks for a span.
Minutes, and often also hours are quite reliable in all but the shortest or most messed up spans.
Days, however, are practically always unreliable, unless one deals with a span that continuously
covers more than two or three days with consistent BCD day codes.


* Add a Context (perhaps even change use of Epoch into Context)

The Context does not only hold static metadata, such as currently handled by Epoch, but may also
handle dynamic metadata, such as the last good day number (and how long ago) .. or just last good
time stamp and its position.

Whenever a backwards time jump/w overlap is detected, something's obviously not rigth.

