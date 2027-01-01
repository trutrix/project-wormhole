# Project Wormhole
### All-in-one library for Bethesda Games

- `ESM` - Active
- `NIF` - Active
- `BA2` - Reads Fallout 4 and Starfield archives
- `BGSM` - Reads `BGSM` and `BGEM`
- `SWF` - Not Started


## ESM
- Cells, worldspaces, quests and dialog are parsed with everything inside them
- Anything without a known layout is kept as bytes (`RawBytes`, `Unhandled`), never dropped
- Field sizes are tested against `es/src/Fallout4.fields_dump.json`
- Working on data driven code generation for each record type
- `RawESM` - `WIP`
  - On demand data for faster editor performance
  - Indexes all top records in less than 300ms
  - Data is only converted to actual record structure on request
- `ESMFull` - `WIP`
  - Parse all data, take advantage of multi-threading
- `SmartESM` - `WIP`
  - Tries to load the data as a game would, prioritizing certain data

## NIF
- Blocks that are unknown or do not match their definition become `NifBlock::Unhandled`, with their type and bytes
- Particle system blocks have no definitions yet
- Needs previous code to be migrated over
- `Current progress:`
  - `Verticies` - `Done`
  - `Normals` - `Done`
  - `UVs` - `Done`
  - `Skeleton` - `WIP` 
    - Merging relies on esm to point to files
  - `Animations` - `Not Started`
  - `Textures` - `WIP` - Needs special post process for modern engines
- `GLTF Export `
  - Can export everything that can be parsed
  - UE5 seems to struggle with importing advanced parts of GLTF skeletons, something about multiple weights

## BA2
- Needs previous code to be migrated over
- Versions 1, 2, 3, 7 and 8, with zlib or LZ4
- Textures are returned with every mip level


## CLI
- Checker - `cargo run --release -p cli -- check "<game folder>/Data"`
  - Runs every parser on all plugins, archives, meshes and materials, and lists what could not be read
- Dumper - `Operational WIP`
  - Dumps all top level field idens and the sizes present in the file
  - Should help identify fixed structs
- Heightmap Extractor - `WIP`
  - I was unsatisfied how long it took creation kit to do this
  - I have achieved this 2 times before, just didn't save the code `:(`

## BGSM
  - `BGSM` and `BGEM` are done, except for Fallout 76 `BGEM` files with glass enabled


## GUI Application
  - Rust has extremely young UI frameworks that are poorly documented
  - May be easier to export libs to different langs
  - Tauri is the frontrunner for rust but requires an enormous amount of effort to get the features I want

# Sources
- Fallout 4 & Creation Kit
- [FO4Edit](https://tes5edit.github.io/) - Best tool there is
- [UESP](https://en.uesp.net/wiki/Skyrim_Mod:Mod_File_Format) - Extremely helpful understanding records and groups
- [NifSkope](https://github.com/niftools/nifskope) - Has almost all info regarding nif files, seems unmaintained right now
- Places I didn't write down (I promise I'll find you again)


# Tests
- Some tests need the game files. Set `FO4_DATA_DIR` (and `FNV_DATA_DIR`) to the `Data` folder if it is not in the default Steam folder

# Project Notes
- Need to switch some types to use standard libs that perform much better (ie `glam` for vecs and matrices)
- `nom_derive` works thusfar but seems poorly suited for versioned files, if we ever want to support all the games this must be addressed
- I want to implement `zerocopy` at some point for transmutations
- Unfortunately I did not account for serializing data back down, making a lot of this project unusable for editing



# Texture Notes
- Textures that end with s have only a r and g channel, not the standard alpha for roughness
  - Unsure which channel is for spec and glossy


# GLTF Notes
- Unreal Engine 5.4 will not import the GLTF files correctly (yet)
  - Exact problem found: [here](https://github.com/EpicGames/UnrealEngine/blob/684b4c133ed87e8050d1fdaa287242f0fe2c1153/Engine/Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFNode.h#L88)
- Blender appears to import correctly
- Needs a ton of debugging