//! Takes the same arguments as Rattle's own driver (rattle/examples/zlib/benchmark/drivers/rattle), and times the same
//! thing: one call from a whole input to a buffer that is ready. DRIVER compress-zlib|decompress-zlib LEVEL [SIZE FILE]..
use std::{hint::black_box, io::Write, time::Instant};

const ROOM: usize = 1 << 26;

#[cfg(not(feature = "libdeflate"))]
fn code(task: &str, level: u32, input: &[u8], output: &mut [u8]) -> usize {
    use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress, Status};
    if task == "compress-zlib" {
        let mut state = Compress::new(Compression::new(level), true);
        assert!(matches!(state.compress(input, output, FlushCompress::Finish).unwrap(), Status::StreamEnd));
        state.total_out() as usize
    } else {
        let mut state = Decompress::new(true);
        assert!(matches!(state.decompress(input, output, FlushDecompress::Finish).unwrap(), Status::StreamEnd));
        state.total_out() as usize
    }
}

#[cfg(feature = "libdeflate")]
fn code(task: &str, level: u32, input: &[u8], output: &mut [u8]) -> usize {
    use libdeflater::{CompressionLvl, Compressor, Decompressor};
    if task == "compress-zlib" {
        Compressor::new(CompressionLvl::new(level as i32).unwrap()).zlib_compress(input, output).unwrap()
    } else {
        Decompressor::new().zlib_decompress(input, output).unwrap()
    }
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let level = words[1].parse().unwrap();
    let mut output = vec![1u8; ROOM];
    for pair in words[2..].chunks(2) {
        let input = std::fs::read(&pair[1]).unwrap();
        let start = Instant::now();
        let written = black_box(code(&words[0], level, black_box(&input), &mut output));
        let time = start.elapsed();
        std::io::stdout().write_all(&output[..written]).unwrap();
        eprintln!("{} {written}", time.as_nanos());
    }
}
