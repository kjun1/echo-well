"""Convert LibreSprite's exported JSON tags and timing to native Godot SpriteFrames."""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RIG_LIST = ROOT.parent / "authoring" / "art" / "rigs.tsv"


def convert(source: Path, actor: str) -> None:
    """Write stable subresource IDs and preserve visible padding in trimmed frames.

    Args:
        source: LibreSprite's exported JSON beside its PNG sheet.
        actor: Runtime actor ID and output resource name.

    Raises:
        ValueError: The export is rotated, empty, mistimed or lacks animation tags.
    """
    metadata = json.loads(source.read_text())
    frames = metadata["frames"]
    if isinstance(frames, dict):
        frames = list(frames.values())
    tags = metadata["meta"]["frameTags"]
    if not frames or not tags:
        raise ValueError(f"{source}: no frames or animation tags")
    sheet = source.parent / Path(metadata["meta"]["image"]).name
    if not sheet.is_file():
        raise FileNotFoundError(sheet)
    result = [f'[gd_resource type="SpriteFrames" load_steps={len(frames) + 2} format=3]',
              '', f'[ext_resource type="Texture2D" path="res://{sheet.relative_to(ROOT)}" id="atlas"]']
    for index, frame in enumerate(frames):
        if frame.get("rotated") or frame["duration"] <= 0:
            raise ValueError(f"{source}: unsupported rotated or untimed frame {index}")
        rect = frame["frame"]
        origin = frame["spriteSourceSize"]
        size = frame["sourceSize"]
        result.extend(["", f'[sub_resource type="AtlasTexture" id="frame_{index:03}"]',
                       'atlas = ExtResource("atlas")',
                       f'region = Rect2({rect["x"]}, {rect["y"]}, {rect["w"]}, {rect["h"]})',
                       f'margin = Rect2({origin["x"]}, {origin["y"]}, {size["w"] - rect["w"]}, {size["h"] - rect["h"]})',
                       'filter_clip = true'])
    animations = []
    for tag in tags:
        indices = list(range(tag["from"], tag["to"] + 1))
        direction = tag.get("direction", "forward")
        if direction in ("reverse", "pingpong_reverse"):
            indices.reverse()
        if direction.startswith("pingpong"):
            indices += indices[-2:0:-1]
        animation = tag["name"].lower()
        samples = [f'{{"duration": {frames[i]["duration"] / 1000:g}, "texture": SubResource("frame_{i:03}")}}'
                   for i in indices]
        loop = "true" if animation == "idle" else "false"
        animations.append(f'{{"frames": [{", ".join(samples)}], "loop": {loop}, '
                          f'"name": &{json.dumps(animation)}, "speed": 1.0}}')
    result.extend(["", "[resource]", "animations = [" + ",\n".join(animations) + "]", ""])
    destination = ROOT / "actors" / "frames" / f"{actor}.tres"
    destination.parent.mkdir(exist_ok=True, parents=True)
    destination.write_text("\n".join(result))


def write_library(actors: list[str]) -> None:
    """Register the imported animations as editor and player dependencies.

    Args:
        actors: Stable rig IDs in authoring manifest order.
    """
    lines = ['[gd_resource type="Resource" format=3]', '',
             '[ext_resource type="Script" path="res://actors/rig_library.gd" id="script"]']
    values = []
    for actor in actors:
        lines.append(f'[ext_resource type="SpriteFrames" path="res://actors/frames/{actor}.tres" id="{actor}"]')
        values.append(f'"{actor}": ExtResource("{actor}")')
    lines += ['', '[resource]', 'script = ExtResource("script")',
              'rigs = Dictionary[String, SpriteFrames]({' + ', '.join(values) + '})', '']
    (ROOT / "actors" / "rigs.tres").write_text("\n".join(lines))


if __name__ == "__main__":
    actors = [line.split("\t") for line in RIG_LIST.read_text().splitlines()]
    rig_ids = [rig for _, rig in actors]
    if len(set(rig_ids)) != len(rig_ids):
        raise ValueError(f"{RIG_LIST}: repeated rig ID")
    for asset, actor_id in actors:
        convert(ROOT / "assets" / "art" / f"{asset}.json", actor_id)
    write_library(rig_ids)
