echo "SETTING UP DIRECTORY"
mkdir -p generated-assets/
rm -rf generated-assets/*
mkdir -p generated-tiles/
rm -rf generated-tiles/*

echo "CARPET GENERATOR"
python tools/carpet_quad_to_tile.py 

echo "TILESET GENERATOR"
python3 tools/tile_generator.py

echo "FONT GENERATOR"
python3 tools/font_to_atlas.py temp-assets/Pixelta.ttf -o generated-assets/pixelta.png

echo "HIGHLIGHT GENERATOR"
python3 tools/highlight_sprite.py

echo "DONE"