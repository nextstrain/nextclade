use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use nextclade::io::fasta::FastaReader;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::fmt::Write;
use std::fs;
use std::hint::black_box;
use std::iter::repeat_with;
use std::path::Path;
use tempfile::TempDir;

const N_RECORDS: usize = 200;
const SEQ_LEN: usize = 30_000;
const LINE_WIDTH: usize = 60;

pub fn bench_fasta_read(c: &mut Criterion) {
  let seqs = random_seqs(N_RECORDS, SEQ_LEN);

  let mut group = c.benchmark_group("fasta_read");
  for (name, line_width, line_end) in [
    ("single_line_lf", None, "\n"),
    ("wrapped_lf", Some(LINE_WIDTH), "\n"),
    ("wrapped_crlf", Some(LINE_WIDTH), "\r\n"),
  ] {
    let data = to_fasta(&seqs, line_width, line_end);
    group.throughput(Throughput::Bytes(data.len() as u64));
    group.bench_function(name, |b| b.iter(|| read_all(black_box(&data))));
  }

  // The path of the command-line interface: input files opened by path
  let data = to_fasta(&seqs, Some(LINE_WIDTH), "\n");
  let dir = TempDir::new().unwrap();
  let filepath = dir.path().join("sequences.fasta");
  fs::write(&filepath, &data).unwrap();
  group.throughput(Throughput::Bytes(data.len() as u64));
  group.bench_function("wrapped_lf_file", |b| {
    b.iter(|| read_all_from_path(black_box(&filepath)));
  });

  group.finish();
}

/// Read every record, and return the total sequence length
fn read_all(data: &str) -> usize {
  sum_seq_len(FastaReader::new(Box::new(data.as_bytes())))
}

/// Read every record of a file, and return the total sequence length
fn read_all_from_path(filepath: &Path) -> usize {
  sum_seq_len(FastaReader::from_path(filepath).unwrap())
}

fn sum_seq_len(reader: FastaReader) -> usize {
  reader.map(|record| record.unwrap().seq.len()).sum()
}

/// Random nucleotide sequences, the same in every run
fn random_seqs(n_records: usize, seq_len: usize) -> Vec<String> {
  let mut rng = StdRng::seed_from_u64(42);
  repeat_with(|| {
    repeat_with(|| char::from(b"ACGT"[rng.gen_range(0..4)]))
      .take(seq_len)
      .collect()
  })
  .take(n_records)
  .collect()
}

/// FASTA text of the sequences, with sequence lines of the given width (one line when `None`) and the given line end
fn to_fasta(seqs: &[String], line_width: Option<usize>, line_end: &str) -> String {
  let mut fasta = String::new();
  for (i, seq) in seqs.iter().enumerate() {
    write!(fasta, ">seq{i} sample description{line_end}").unwrap();
    for line in seq.as_bytes().chunks(line_width.unwrap_or(usize::MAX)) {
      fasta.push_str(str::from_utf8(line).unwrap());
      fasta.push_str(line_end);
    }
  }
  fasta
}

criterion_group!(benches, bench_fasta_read);
criterion_main!(benches);
