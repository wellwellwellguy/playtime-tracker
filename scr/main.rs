mod codec;
mod discovery;
mod launcher;
mod vm;

use std::sync::mpsc;
use std::thread;

use codec::CodecPipeline;
use discovery::DiscoveryEngine;
use launcher::CeremonyLauncher;
use vm::{CommandVm, OpCode};

fn main() {
    let target_url = "https://wellwellwellguy.github.io/psn-playtime-tracker/";

    let program = vec![
        OpCode::PushChunk("wellwellwellguy.github.io".into()),
        OpCode::PushChunk("https://".into()),
        OpCode::SwapTop,
        OpCode::JoinWithDelimiter("/".into()),
        OpCode::PushChunk("psn-playtime-tracker/".into()),
        OpCode::SwapTop,
        OpCode::JoinWithDelimiter("".into()),
        OpCode::AssertNonEmpty,
        OpCode::Halt,
    ];

    let (tx_encoded, rx_encoded) = mpsc::channel::<(String, u64)>();
    let (tx_decoded, rx_decoded) = mpsc::channel::<String>();

    let encoder_thread = thread::spawn(move || {
        let mut vm = CommandVm::new();
        let assembled = vm.execute(&program).expect("VM execution failed");
        let codec = CodecPipeline::new(0x5A);
        let encoded = codec.encode_layered(&assembled);
        let sum = codec.checksum(&encoded);
        tx_encoded.send((encoded, sum)).expect("Channel to decoder closed");
    });

    let decoder_thread = thread::spawn(move || {
        let (encoded, expected_sum) = rx_encoded.recv().expect("No encoded payload received");
        let codec = CodecPipeline::new(0x5A);
        let actual_sum = codec.checksum(&encoded);
        assert_eq!(expected_sum, actual_sum, "Checksum mismatch");

        let decoded = codec.decode_layered(&encoded).expect("Decoding failed");
        tx_decoded.send(decoded).expect("Channel to main closed");
    });

    let final_url = rx_decoded.recv().expect("No final URL received");

    encoder_thread.join().ok();
    decoder_thread.join().ok();

    assert_eq!(final_url, target_url);

    let candidate = DiscoveryEngine::select_best_candidate();
    let launcher = CeremonyLauncher::new();

    match launcher.launch_with_ceremony(&candidate, &final_url) {
        Ok(()) => println!("Successfully opened: {final_url}"),
        Err(err) => eprintln!("Failed: {err}"),
    }
}