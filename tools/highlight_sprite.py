from PIL import Image
import json


def outline_sprite(
    input_path: str,
    output_path: str,
    color: str = "FFFF00",
    thickness: int = 1
):
    if thickness < 1:
        raise ValueError("Thickness must be at least 1")

    # Parse RGB/RGBA outline color
    color = color.lstrip("#")
    if len(color) == 6:
        outline_color = tuple(bytes.fromhex(color)) + (255,)
    elif len(color) == 8:
        outline_color = tuple(bytes.fromhex(color))
    else:
        raise ValueError("Color must be RRGGBB or RRGGBBAA")

    image = Image.open(input_path).convert("RGBA")

    width, height = image.size

    # Expand canvas by thickness on every side
    expanded = Image.new(
        "RGBA",
        (width + thickness * 2, height + thickness * 2),
        (0, 0, 0, 0)
    )
    expanded.paste(image, (thickness, thickness))

    image = expanded
    width, height = image.size

    pixels = image.load()
    result = image.copy()
    output = result.load()

    # Check all neighboring pixels within thickness
    neighbors = [
        (dx, dy)
        for dy in range(-thickness, thickness + 1)
        for dx in range(-thickness, thickness + 1)
        if dx != 0 or dy != 0
    ]

    for y in range(height):
        for x in range(width):
            # Only outline fully transparent pixels
            if pixels[x, y][3] != 0:
                continue

            for dx, dy in neighbors:
                nx, ny = x + dx, y + dy

                if 0 <= nx < width and 0 <= ny < height:
                    if pixels[nx, ny][3] > 0:
                        output[x, y] = outline_color
                        break

    result.save(output_path)


if __name__ == "__main__":
    json_file = "sprites_to_highlight.json"
    with open(json_file, "r") as f:
        reg = json.load(f)

    for entry in reg:
        print(entry)
        outline_sprite(
            entry["in"],
            entry["out"],
            entry.get("color", "FFFF00"),
            entry.get("thickness", 1)
        )