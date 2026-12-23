# World return, radio and opponent appearance evidence

[Specification](../specs/world-return-radio-and-rides.md)

Read the PC retail executable's respawn selection and location routines,
the police speech synchronization, breakaway, queue clearing, playback busy
and dispatch expiry routines, and the AI vehicle factory and ride part pickers.
The location routine transforms the marker and rotates the forward axis.
The speech synchronization tests pursuit state before reading channel status.
Queue clearing releases waiting requests separately from the audio stop call
on a forced exit. The factory reaches the three-way part picker for an unbuilt
ride, before requesting the same hardware as for authored cars. Slot identities
are from the installed car part layout. The generic ride constructor sets
the flag used by the base paint filter. The rejected brand matches the
installed PEARL identifier. Controlled calls into the PC image confirmed the
three slot orders, position and heading at five angles and seven speech
transitions with synthetic pursuit, timing and channel inputs. No executable data or recordings are
distributed. Static observations do not establish timing in a live pursuit,
specific paint frequencies, or a match for the random sequence.
