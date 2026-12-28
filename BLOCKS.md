# Block diagrams: Ambient-Compensator.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M417 Ambient Compensator

Read from: [rust/src/lib.rs](rust/src/lib.rs)

```mermaid
flowchart LR
    M417__input(["INPUT"])
    M417__chain_on{{"CHAIN ON"}}
    M417__pre_gain[/"PRE GAIN"\]
    M417__drive_in["DRIVE IN"]
    M417__key(["KEY MICROPHONE"])
    M417__programme_detector>"PROGRAMME DETECTOR"]
    M417__pause[["PAUSE GATE"]]
    M417__leak(("LEAK REMOVAL"))
    M417__noise>"NOISE AVERAGE"]
    M417__reference[("SET REFERENCE")]
    M417__computer[["GAIN COMPUTER"]]
    M417__slew[["SLEW LIMIT"]]
    M417__in_switch{{"IN"}}
    M417__gain[/"PROGRAMME GAIN"\]
    M417__output_detector>"OUTPUT DETECTOR"]
    M417__lamps>"GAIN LAMPS"]
    M417__drive_out["DRIVE OUT"]
    M417__trim_out[/"OUTPUT TRIM"\]
    M417__output(["OUTPUT"])
    M417__input --> M417__chain_on
    M417__chain_on --> M417__pre_gain
    M417__pre_gain --> M417__drive_in
    M417__drive_in --> M417__in_switch
    M417__in_switch --> M417__gain
    M417__key --> M417__leak
    M417__leak --> M417__noise
    M417__in_switch --> M417__programme_detector
    M417__programme_detector -.-> M417__pause
    M417__pause -.-> M417__noise
    M417__noise -.-> M417__reference
    M417__noise -.-> M417__computer
    M417__reference -.-> M417__computer
    M417__computer -.-> M417__slew
    M417__slew -.-> M417__gain
    M417__gain -.-> M417__output_detector
    M417__output_detector -.-> M417__leak
    M417__slew -.-> M417__lamps
    M417__noise -.-> M417__lamps
    M417__gain --> M417__drive_out
    M417__drive_out --> M417__trim_out
    M417__trim_out --> M417__output
    M417__chain_on --> M417__output
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| INPUT | input | Planar audio of the flow, processed in place | – |
| CHAIN ON | switch | Insert off in the chain: the whole insert is bypassed, pre and post stage included | `racks/m417/on` |
| PRE GAIN | gain | Host pre stage (Ward-Beck-Plugin-Core): -20 to +40 dB | `racks/m417/pre_gain_db` |
| DRIVE IN | dynamics | Soft clip tanh(k x) / tanh(k), k = drive % / 10; none at 0 % | `racks/m417/pre_drive` |
| KEY MICROPHONE | input | Sensing microphone in the zone; its channels' powers are averaged. No KEY: straight through | – |
| PROGRAMME DETECTOR | detector | Mean power of the programme input, one pole 20 ms | – |
| PAUSE GATE | control | GATED: sample the KEY only after the programme is under -50 dBFS for 0.25 s; CONT: always | `racks/m417/mode` |
| LEAK REMOVAL | mixer | CONT only: subtracts LEAK (-60 = none to 0 dB) times the programme output power from each KEY power sample | `racks/m417/leak_db` |
| NOISE AVERAGE | detector | One pole on the crowd power, time constant RESPONSE / 8 (RESPONSE 1 to 60 s) | `racks/m417/response_s` |
| SET REFERENCE | store | REF -80 to -20 dBFS, noise at which gain is unity; SET takes the noise now | `racks/m417/ref_db` `racks/m417/set` |
| GAIN COMPUTER | control | RATIO (0 to 2 dB per dB) x (noise - REF), held between 0 and MAX GAIN (0 to 20 dB) | `racks/m417/ratio` `racks/m417/max_gain_db` |
| SLEW LIMIT | control | Updated every 32 samples of a block; moves at most 40 dB per RESPONSE | – |
| IN | switch | IN out: the audio passes unchanged and detection stops | `racks/m417/insert` |
| PROGRAMME GAIN | gain | Same gain on every programme channel; no added delay | – |
| OUTPUT DETECTOR | detector | Mean power of what leaves, one pole 20 ms, fed to LEAK REMOVAL | – |
| GAIN LAMPS | meter | Gain lamps at 1, 3, 6, 10 and 15 dB; noise level in dBFS | – |
| DRIVE OUT | dynamics | The same soft clip after the module | `racks/m417/out_drive` |
| OUTPUT TRIM | gain | Host post stage: -20 to +20 dB | `racks/m417/out_db` |
| OUTPUT | output | The flow after the insert | – |
