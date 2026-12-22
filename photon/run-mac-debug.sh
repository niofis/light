cargo build && ../target/debug/photon --scene ../sample-scene.zip --png --samples 10 --width 1280 --height 720 --accelerator bvh --bvh-build-method sah4 --threads 1 | open -f -a Preview.app
