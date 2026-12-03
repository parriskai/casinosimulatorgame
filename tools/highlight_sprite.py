from PIL import Image
import json


def outline_sprite(input_path: str, output_path: str, color: str = "FFFF00"):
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

    # Expand canvas by 1 pixel on every side
    expanded = Image.new("RGBA", (width + 2, height + 2), (0, 0, 0, 0))
    expanded.paste(image, (1, 1))

    image = expanded
    width, height = image.size

    pixels = image.load()
    result = image.copy()
    output = result.load()

    

    # Check all 8 neighboring pixels
    neighbors = [
        (-1, -1), (0, -1), (1, -1),
        (-1,  0),          (1,  0),
        (-1,  1), (0,  1), (1,  1),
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
        outline_sprite(entry["in"], entry["out"], entry.get("color", "FFFF00"))