# OpenCreator

An experimental, open-source video editor that works with AI agents.

This starter is deliberately built without `eframe`. It wires `winit`, `wgpu`,
`egui-winit`, and `egui-wgpu` together directly so the application owns its
window lifecycle and GPU rendering.

## Run it

Install the current stable Rust toolchain, then run:

```sh
cargo run
```

The first build takes longer because `wgpu` and its platform graphics backend
must compile. Later builds are incremental.

At launch, the application shows startup progress for the graphics device and
editor workspace before presenting an empty editor shell. Its resizable media,
viewer, inspector, and timeline regions are ready to be filled as real editing
features are added.

## Current architecture

```text
winit event loop
    └── wgpu surface and command encoder
        └── egui-wgpu render pass
            └── editor shell and theme
```

The next vertical slice is: select a local video, decode it on a media thread,
upload frames to a `wgpu` texture, and present that texture in the viewer.
