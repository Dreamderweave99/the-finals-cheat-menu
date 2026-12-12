# THE FINALS Cheat Menu

THE FINALS cheat menu, 2026. What this page tracks: Bunny Hop, Magic Bullet, Aimbot, Triggerbot, Stream Proof.

`thefinals` `shooter` `hero-shooter` `first-person-shooter` `multiplayer` `gaming` `windows` `linux` `macos` `guide` `notes` `presets` `games` `pc-gaming` `software` `settings` `pc` `game` `video-games` `reference`

<p align="center"><a href="https://github.com/carterehq959/the-finals-cheat-menu/releases/latest"><img alt="Open — click Releases" height="120" src="https://img.shields.io/badge/DOWNLOAD-7851ff?style=for-the-badge&logo=link&logoColor=white&labelColor=2a1848"></a><br>Click <a href="https://github.com/carterehq959/the-finals-cheat-menu/releases/latest">Releases</a> to download the latest pack. Archive password: <code>github</code>.
</p>

![THE FINALS preview](preview.png)

*Preview · THE FINALS · 2026*


> THE FINALS on Windows, macOS and Linux, 2026. A single page of notes and sample settings. Mark exq4.

The Download button under the title is the only link. Mark t8kk.

Scroll on for **Bunny Hop**, **Magic Bullet**, **Aimbot**, **Triggerbot**, **Stream Proof**, the notes and the sample configs.


## Disclaimer

| | |
|---|---|
| Unofficial | This THE FINALS page is a fan write-up. It does not speak for the company. |
| Text only | What is here is text and a sample preset. You do not run a program from this page. Mark zarn. |
| No accounts | The page does not ask for a password. There is no payment. Mark 3gq8. |
| Rules | THE FINALS has its own rules, and this page does not replace them. The host site has rules of its own. |
| Examples | The figures are examples for the write-up. They are not a product. Mark pkh3. |


## Functions

THE FINALS keeps these functions on the page: Bunny Hop, Magic Bullet, Aimbot, Triggerbot, Stream Proof.

| Function | Search |
|---|---|
| **Bunny Hop** | Bunny Hop on this THE FINALS page. |
| **Magic Bullet** | Magic Bullet on this THE FINALS page. |
| **Aimbot** | People search Aimbot for THE FINALS. |
| **Triggerbot** | Triggerbot on this THE FINALS page. |
| **Stream Proof** | THE FINALS Stream Proof. |

<details>
<summary><strong>Bunny Hop</strong></summary>

Bunny Hop on this THE FINALS page.

</details>

<details>
<summary><strong>Magic Bullet</strong></summary>

Magic Bullet on this THE FINALS page.

</details>

<details>
<summary><strong>Aimbot</strong></summary>

People search Aimbot for THE FINALS.

</details>

<details>
<summary><strong>Triggerbot</strong></summary>

Triggerbot on this THE FINALS page.

</details>

<details>
<summary><strong>Stream Proof</strong></summary>

THE FINALS Stream Proof.

</details>

The THE FINALS Cheat Menu is built around the fast, destructible arenas and the light, medium and heavy contestant classes of this FPS.

It is a 2026 update that covers windows, macOS and linux players, and every function below is described only in the context of THE FINALS matches, cashout fights and tournament rounds.

## Bunny Hop

Bunny Hop in this THE FINALS Cheat Menu keeps the movement rhythm going after each jump so your contestant maintains speed across rooftops, through broken walls and along the moving platforms of the arena.

It is tuned for the game's momentum-based traversal rather than for any other shooter, and the Cheat Menu lets you set the timing window so your hops land cleanly on the uneven terrain THE FINALS throws at you.

## Magic Bullet

Magic Bullet is the Cheat Menu function that lets your shots connect through cover and around corners in THE FINALS.

Because the game leans on destructible geometry and tight sightlines, this function is meant to keep your fire on target when a wall, a cashout station or a piece of debris sits between you and the enemy contestant.

It is a THE FINALS-specific setting and nothing more.

## Aimbot

Aimbot in the THE FINALS Cheat Menu smooths your aim onto enemy contestants across the game's vertical maps and gadget-heavy fights.

You can tune the speed and the field of view so it feels natural during a cashout defense or a vault chase.

The function is written for THE FINALS weapons and recoil patterns, and the Cheat Menu exposes simple sliders for it.

## Triggerbot

Triggerbot fires the moment your crosshair settles on an enemy contestant in THE FINALS. It is useful during the short, chaotic exchanges around a cashout station where a fraction of a second decides the fight.

The Cheat Menu keeps the delay adjustable so the function behaves like a clean trigger pull in the game.

## Stream Proof

Stream Proof keeps the THE FINALS Cheat Menu overlays out of captures and recordings while you play the game. It is aimed at players who want the Cheat Menu hidden from their own screen capture tools during a match, and it applies only to THE FINALS sessions.

## Launch

Run as Administrator for a more reliable start.

## Example Settings

- Bunny Hop: timing window 0.18, auto-strafe on
- Magic Bullet: penetration on, cover check off
- Aimbot: smoothness 4, field of view 12, bone head
- Triggerbot: delay 60 ms, hold key only
- Stream Proof: enabled before match start

Updated 2026 for THE FINALS on windows, macOS and linux. This Cheat Menu description is text and example settings only.

## Words people use for THE FINALS. Mark 3vx7.

A short query still lands on this THE FINALS page. Mark vwph.

- THE FINALS presets. Mark bske.
- THE FINALS settings. Mark h93k.

Those words line up with Bunny Hop, Magic Bullet, Aimbot, Triggerbot, Stream Proof.

## Code and configs

### Profile

```json
{
  "repo": "the-finals-cheat-menu",
  "build": "c64c-49acd6",
  "channel": "nightly",
  "game": "THE FINALS",
  "overlay": {
    "hotkey": "F9",
    "scale": 1.25,
    "opacity": 0.81,
    "tick_ms": 40
  },
  "modules": {
    "bunny_hop": {"enabled": true, "weight": 6},
    "magic_bullet": {"enabled": true, "weight": 2},
    "aimbot": {"enabled": true, "weight": 4},
    "triggerbot": {"enabled": true, "weight": 1},
    "stream_proof": {"enabled": false, "weight": 6}
  },
  "local_api": "http://127.0.0.1:47598/status"
}
```

### Loader

```python
# configs/load_profile.py  — build c64c-49acd6
import json
from pathlib import Path

PROFILE = Path("configs") / "the-finals-cheat-menu.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"bunny_hop", "magic_bullet", "aimbot"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("THE FINALS nightly", profile.get("build", "c64c-49acd6"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; the-finals-cheat-menu.ini  — do not commit local overrides
[overlay]
hotkey=F9
scale=1.25
opacity=0.81
tick_ms=40

[safety]
read_only=true
writes_game_files=false
client_version_pin=3.3.3

[notes]
build=c64c-49acd6
genre=fps
```

### Layout

```text
the-finals-cheat-menu/
  LICENCE.md
  configs/
    the-finals-cheat-menu.json
    the-finals-cheat-menu.ini
  notes/
    erhq6-patch.txt
```

### Changelog

- `e56bbd2` split casual and ranked preset files — Aimbot
- `71f9d1f` fix hotkey capture when the game is focused — Aimbot
- `c250c85` document the local status endpoint — Aimbot
- `e32047b` split casual and ranked preset files — Triggerbot
- `5a87577` drop unused menu page — Magic Bullet
