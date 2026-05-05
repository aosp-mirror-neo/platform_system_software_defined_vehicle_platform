// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::path::Path;
use std::process::Command;

const WAV_FILE: &str = "res/ring_sound.wav";
const PLAYBACK_DEVICES: [(i32, i32); 3] = [(0, 0), (0, 1), (0, 2)];
const CAPTURE_DEVICE: (i32, i32) = (0, 0);

#[test]
fn test_playback() {
    // Verify successful execution of ALSA audio playback APIs by recording a second of audio with
    // tinyplay2. This doesn't verify the audio data gets to the host; we handle this with a
    // separate end-to-end test.
    //
    // On failure, tinyplay2 will exit with a error status code and make expect() fail
    for (card, device) in PLAYBACK_DEVICES {
        let status = Command::new("tinyplay2")
            .arg("-D")
            .arg(card.to_string())
            .arg("-d")
            .arg(device.to_string())
            .arg(WAV_FILE)
            .status()
            .expect("failed to start tinyplay2");
        assert!(
            status.success(),
            "failed to play WAV file {} on /dev/snd/pcmC{}D{}p, exit code: {:?}",
            WAV_FILE,
            card,
            device,
            status.code()
        );
    }
}

#[test]
fn test_record() {
    const TMP_WAV_FILE: &str = "res/tmp.wav";
    const PLAYBACK_DEVICE: (i32, i32) = PLAYBACK_DEVICES[0];

    // Verify successful execution of ALSA audio capture APIs by recording a second of audio with
    // tinycap2. Captured audio contents are not verified, this will be handled by a separate
    // end-to-end test.
    //
    // On failure, tinycap2 will exit with a error status code and make expect() fail.
    let status = Command::new("tinycap2")
        .arg(TMP_WAV_FILE)
        .arg("-D")
        .arg(CAPTURE_DEVICE.0.to_string())
        .arg("-d")
        .arg(CAPTURE_DEVICE.1.to_string())
        .arg("-t")
        .arg("1")
        .status()
        .expect("failed to start tinycap2");
    assert!(
        status.success(),
        "failed to record WAV file {}, exit code: {:?}",
        TMP_WAV_FILE,
        status.code()
    );

    // Check that the recording exists and can be played.
    assert!(Path::new(TMP_WAV_FILE).exists());

    let status = Command::new("tinyplay2")
        .arg("-D")
        .arg(PLAYBACK_DEVICE.0.to_string())
        .arg("-d")
        .arg(PLAYBACK_DEVICE.1.to_string())
        .arg(TMP_WAV_FILE)
        .status()
        .expect("failed to start tinyplay2");
    assert!(
        status.success(),
        "failed to play recorded WAV file {}, exit code: {:?}",
        TMP_WAV_FILE,
        status.code()
    );
}

#[test]
fn test_controls() {
    // Verify the ability to manipulate ALSA playback controls (volume and mute)
    // using tinymix2. This test ensures the control names are valid.
    for (card, device) in PLAYBACK_DEVICES {
        let controls = [
            format!("Master Playback Volume (C{card}D{device})"),
            format!("Master Playback Mute (C{card}D{device})"),
        ];
        for control_name in controls {
            let status = Command::new("tinymix2")
                .arg("set")
                .arg(control_name.clone())
                .arg("100%")
                .status()
                .expect("failed to start tinymix2");
            assert!(
                status.success(),
                "failed to set audio control {}, exit code: {:?}",
                control_name,
                status.code()
            );
        }
    }
}
