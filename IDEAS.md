# iperf3ct

A software suite that coordinates and automates iperf3 testing across multiple hosts, stores data in a central database and provides tools for producing reports and in-depth visual analyses.

## Basic Architecture
- Centralised coordination and control server
- Managed through a web console
- Remote servers and clients are added to the central server in the form of SSH credentials and connection specifics
- The remote server coordinates testing between two nominated hosts (a client and a server)
- Users can choose from a variety of preset tests, write their own or include prefixes (for handling things like numactl pinning)
- Supports Windows and Linux hosts
- Host profiling - when adding hosts to the app, an initial inventory is performed and details relating to the hardware, settings etc. are captured.
- Profile deltas/diffs - before each test, a full capture of settings is performed and any differences between these settings and the new settings is recorded, with the host profile being updated accordingly. This makes it possible to determine the exact settings used when tests were performed.
