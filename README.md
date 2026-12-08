## zKill Corp Monitor

### Description

A simple bot that monitor zkillboard feed for killmail / lossmail of your EVE Online corporation and post them to Discord.

### Installation from source

#### Dependencies

* `rustc 1.96.0`
* `cargo 1.96.0`

#### Installation

##### Global installation

```sh
cargo install --git https://github.com/WilliamWeist/zkill_corp_monitor
```
Executable will be in `~/.cargo/bin/zkill_corp_monitor`

##### Manual installation

```sh
git clone https://github.com/WilliamWeist/zkill_corp_monitor
cd zkill_corp_monitor/
cargo build --release
```
Executable will be in `target/release/zkill_corp_monitor`

#### Configuration

Run once to generate template configuration file.
*Configuration file localtion*
```
// Linux:   /home/alice/.config/zkill_corp_monitor/config.toml
// Windows: C:\Users\Alice\AppData\Roaming\william_tools\zkill_corp_monitor\config.toml
// macOS:   /Users/Alice/Library/Application Support/william_tools.zkill_corp_monitor/config.toml
```
* To get your corporation ID see zkillboard URL: `https://zkillboard.com/corporation/<CORP_ID>/`
* To generate your discord webhook URL: [Making a Webhook](https://support.discord.com/hc/en-us/articles/228383668-Intro-to-Webhooks)

### Authors

William Weist

![Static Badge](https://img.shields.io/badge/william__weist-Discord-5865F2?style=flat)


### License

This project is licensed under the MIT License - see the [LICENSE](LICENSE.md) file for details

### Acknowledgments

* [zKillboard R2Z2](https://github.com/zKillboard/zKillboard/wiki/API-(R2Z2))