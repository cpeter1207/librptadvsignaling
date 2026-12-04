# librptadvsignaling

Portable GPIO pulse and parallel signaling component for rpt_advanced.

The version-one `rptadv.signaling` C descriptor owns opaque pulse state and
the RTX first-program delay state. A GPIO adapter supplies per-handle elapsed
monotonic nanoseconds to `evaluate`, and supplies pin-write and delay callbacks
to parallel operations. The provider does not open hardware devices or read a
clock. Pulse deadlines begin when the service owner observes a publication.
The descriptor creates pulse handles through a status return and output
pointer. Boolean flags cross the C ABI as `uint32_t`, with zero false and
nonzero true.

This implementation moves pulse publication/evaluation from
`rptadv-gpio-adapter/src/lib.rs` and binary-channel/RTX sequencing from
`rptadv-gpio-adapter/src/parallel.rs` at commit
`3e662f9be4f6b9731cc4380165afe998e3fda642`. The adapter retains device
ownership, output-pin validation, writes, timing, and error translation.

Alpha 2 adds the optional ABI-1 tail operation `program_rbi1` for DHE Generic
RBI-1 firmware 3.1 and later. It encodes the radio settings and produces the
clock and data sequence through the adapter's callbacks. The descriptor size
identifies the added operation and the library keeps SONAME 1.

See `include/rptadvsignaling/rptadvsignaling.h` for lifecycle and ABI details.
