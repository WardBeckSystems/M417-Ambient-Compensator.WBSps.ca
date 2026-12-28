# MIDI 2.0 profile: Ambient-Compensator.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## racks (bucket CONTROL, 19)

Profile `7D 00 00 13 01`. Resources: ResourceList, DeviceInfo, State, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

| Parameter | Kind |
|---|---|
| `racks/m417/insert` | bool |
| `racks/m417/leak_db` | number |
| `racks/m417/max_gain_db` | number |
| `racks/m417/mode` | number |
| `racks/m417/on` | bool |
| `racks/m417/out_db` | number |
| `racks/m417/out_drive` | number |
| `racks/m417/pre_drive` | number |
| `racks/m417/pre_gain_db` | number |
| `racks/m417/ratio` | number |
| `racks/m417/ref_db` | number |
| `racks/m417/response_s` | number |
| `racks/m417/set` | action |

A further copy of a rack module is `racks/<module>-<number>/...`, with the same parameters.
