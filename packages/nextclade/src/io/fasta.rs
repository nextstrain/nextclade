use crate::alphabet::aa::from_aa_seq;
use crate::constants::REVERSE_COMPLEMENT_SUFFIX;
use crate::gene::gene_map::GeneMap;
use crate::io::compression::Decompressor;
use crate::io::file::{OutputWriter, create_file_or_stdout, is_path_stdin, open_file_or_stdin, open_stdin};
use crate::io::fs::read_file_to_string;
use crate::translate::translate_genes::CdsTranslation;
use crate::utils::error::join_errors;
use crate::utils::string::truncate_right;
use crate::{make_error, make_internal_error};
use color_eyre::{Section, SectionExt};
use eyre::{Report, WrapErr};
use log::{info, trace};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::vec;
use tinytemplate::TinyTemplate;

const UTF8_BYTE_ORDER_MARK: char = '\u{feff}';

pub const fn is_char_allowed(c: char) -> bool {
  c.is_ascii_alphabetic() || c == '*'
}

#[derive(Clone, Default, Debug, Deserialize, Serialize, schemars::JsonSchema, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FastaRecord {
  pub seq_name: String,
  pub seq: String,
  pub index: usize,
}

/// Reader of FASTA records, from one or several files read one after another
///
/// Yields every record of the input in order, also a record without a name or without a sequence, and ends at the
/// end of the input or after the first error.
///
/// Skips blank lines and comment lines, which start with `;` or `#`, everywhere in the input. Comment lines carry
/// metadata about the file and never carry sequence data.
///
/// Accepts Unix and Windows line ends, and a UTF-8 byte-order mark at the start of each file. Rejects input that is
/// not valid UTF-8 text, with an error that names the file and the line.
pub struct FastaReader<'a> {
  /// Input being read
  current: Option<FastaInput<'a>>,
  /// Inputs after the current one, in input order
  rest: vec::IntoIter<FastaInput<'a>>,
  line: Vec<u8>,
  /// Name of the next record, when the previous record ended at its header line
  next_name: Option<String>,
  index: usize,
  failed: bool,
}

impl<'a> FastaReader<'a> {
  pub fn new(reader: Box<dyn BufRead + 'a>) -> Self {
    Self::from_inputs(vec![FastaInput::new(reader, "the input")])
  }

  pub fn from_str(contents: &'a impl AsRef<str>) -> Result<Self, Report> {
    let reader = contents.as_ref().as_bytes();
    Ok(Self::new(Box::new(reader)))
  }

  pub fn from_str_and_path(contents: &'static str, filepath: impl AsRef<Path>) -> Result<Self, Report> {
    let filepath = filepath.as_ref();
    let decompressor = Decompressor::from_str_and_path(contents, filepath)?;
    let reader = BufReader::new(decompressor);
    Ok(Self::from_inputs(vec![FastaInput::new(
      Box::new(reader),
      input_name(filepath),
    )]))
  }

  pub fn from_path(filepath: impl AsRef<Path>) -> Result<Self, Report> {
    Self::from_paths(&[filepath])
  }

  /// Reads multiple files sequentially given a set of paths
  pub fn from_paths<P: AsRef<Path>>(filepaths: &[P]) -> Result<Self, Report> {
    if filepaths.is_empty() {
      info!("Reading input fasta from standard input");
      return Ok(Self::from_inputs(vec![FastaInput::new(
        open_stdin()?,
        "standard input",
      )]));
    }

    let inputs = filepaths
      .iter()
      .map(|filepath| -> Result<FastaInput<'a>, Report> {
        let reader = open_file_or_stdin(Some(filepath))?;
        Ok(FastaInput::new(reader, input_name(filepath.as_ref())))
      })
      .collect::<Result<Vec<_>, Report>>()?;

    Ok(Self::from_inputs(inputs))
  }

  fn from_inputs(inputs: Vec<FastaInput<'a>>) -> Self {
    let mut inputs = inputs.into_iter();
    Self {
      current: inputs.next(),
      rest: inputs,
      line: vec![],
      next_name: None,
      index: 0,
      failed: false,
    }
  }

  /// Read the next record, or return `None` at the end of the input
  fn read_next(&mut self) -> Result<Option<FastaRecord>, Report> {
    let seq_name = match self.next_name.take() {
      Some(seq_name) => seq_name,
      None => match self.read_first_name()? {
        Some(seq_name) => seq_name,
        None => return Ok(None),
      },
    };

    let mut seq = String::new();
    while let Some(line) = self.read_line()? {
      match line {
        Line::Header(next_name) => {
          self.next_name = Some(next_name);
          break;
        }
        Line::Sequence(fragment) => push_sequence_fragment(&mut seq, fragment),
        Line::Blank | Line::Comment => {}
      }
    }

    let record = FastaRecord {
      seq_name,
      seq,
      index: self.index,
    };
    self.index += 1;

    Ok(Some(record))
  }

  /// Skip the blank and comment lines before the first record, and return the name of the first record
  fn read_first_name(&mut self) -> Result<Option<String>, Report> {
    while let Some(line) = self.read_line()? {
      match line {
        Line::Header(seq_name) => return Ok(Some(seq_name)),
        Line::Sequence(_) => return make_error!("Expected character '>' at record start."),
        Line::Blank | Line::Comment => {}
      }
    }
    Ok(None)
  }

  /// Read and classify the next line, or return `None` after the last line of the last input
  ///
  /// A line ends at `\n`, and a `\r` before it is removed, so that Unix and Windows line ends both work.
  fn read_line(&mut self) -> Result<Option<Line<'_>>, Report> {
    while let Some(input) = &mut self.current {
      self.line.clear();
      let n_bytes = input
        .reader
        .read_until(b'\n', &mut self.line)
        .wrap_err_with(|| format!("When reading {}", input.name))?;
      if n_bytes == 0 {
        self.current = self.rest.next();
        continue;
      }
      input.line_number += 1;

      let Ok(line) = str::from_utf8(strip_line_end(&self.line)) else {
        return make_error!(
          "Line {} of {} is not valid UTF-8 text. Convert the input to UTF-8, for example with 'iconv -f <encoding of the input> -t UTF-8'",
          input.line_number,
          input.name
        );
      };
      let line = if input.line_number == 1 {
        line.strip_prefix(UTF8_BYTE_ORDER_MARK).unwrap_or(line)
      } else {
        line
      };
      return Ok(Some(parse_line(line)));
    }
    Ok(None)
  }
}

impl Iterator for FastaReader<'_> {
  type Item = Result<FastaRecord, Report>;

  fn next(&mut self) -> Option<Self::Item> {
    if self.failed {
      return None;
    }
    let result = self.read_next().transpose();
    self.failed = matches!(result, Some(Err(_)));
    result
  }
}

/// One input file of a FASTA reader
struct FastaInput<'a> {
  reader: Box<dyn BufRead + 'a>,
  /// Name of the input in error messages, such as `file 'sequences.fasta'`
  name: String,
  /// Number of the last line read
  line_number: usize,
}

impl<'a> FastaInput<'a> {
  fn new(reader: Box<dyn BufRead + 'a>, name: impl Into<String>) -> Self {
    Self {
      reader,
      name: name.into(),
      line_number: 0,
    }
  }
}

/// Line of FASTA input
enum Line<'a> {
  /// Header line, with the name of its record
  Header(String),
  Comment,
  /// Empty line, or a line of whitespace only
  Blank,
  Sequence(&'a str),
}

/// Name of an input file in error messages
fn input_name(filepath: &Path) -> String {
  if is_path_stdin(filepath) {
    "standard input".to_owned()
  } else {
    format!("file '{}'", filepath.display())
  }
}

/// Remove the line end, `\n` or `\r\n`, from a line
fn strip_line_end(line: &[u8]) -> &[u8] {
  let line = line.strip_suffix(b"\n").unwrap_or(line);
  line.strip_suffix(b"\r").unwrap_or(line)
}

/// Classify a line, given without its line end, by its first character
///
/// Comment lines start with `;`, as in the original (Pearson) FASTA format, or with `#`, as in the readers of the FASTA
/// programs.
fn parse_line(line: &str) -> Line<'_> {
  if let Some(name) = line.strip_prefix('>') {
    return Line::Header(name.trim().to_owned());
  }
  match line.chars().next() {
    Some(';' | '#') => Line::Comment,
    Some(c) if !c.is_whitespace() => Line::Sequence(line),
    _ if line.trim().is_empty() => Line::Blank,
    _ => Line::Sequence(line),
  }
}

/// Append the allowed characters of a sequence line to the sequence, in upper case
///
/// Copies a line of allowed characters only, the usual case, in one piece, because a copy per character costs most of
/// the reading time.
fn push_sequence_fragment(seq: &mut String, fragment: &str) {
  if fragment.bytes().all(|byte| is_char_allowed(char::from(byte))) {
    let start = seq.len();
    seq.push_str(fragment);
    if let Some(appended) = seq.get_mut(start..) {
      appended.make_ascii_uppercase();
    }
  } else {
    seq.extend(
      fragment
        .bytes()
        .filter(|&byte| is_char_allowed(char::from(byte)))
        .map(|byte| char::from(byte.to_ascii_uppercase())),
    );
  }
}

pub fn read_many_fasta<P: AsRef<Path>>(filepaths: &[P]) -> Result<Vec<FastaRecord>, Report> {
  FastaReader::from_paths(filepaths)?.collect()
}

pub fn read_one_fasta_from_file(filepath: impl AsRef<Path>) -> Result<FastaRecord, Report> {
  let filepath = filepath.as_ref();
  let contents = read_file_to_string(filepath)?;
  let reader = FastaReader::from_str(&contents)?;
  read_one_fasta_from_fasta_reader(reader).wrap_err_with(|| format!("When parsing FASTA file {}", filepath.display()))
}

pub fn read_one_fasta_from_str(contents: impl AsRef<str>) -> Result<FastaRecord, Report> {
  let contents = contents.as_ref();
  let reader = FastaReader::from_str(&contents)?;
  read_one_fasta_from_fasta_reader(reader)
    .wrap_err("When reading FASTA string")
    .with_section(|| truncate_right(contents, 100, "...").header("FASTA string was:"))
}

pub fn read_one_fasta_from_reader(reader: impl BufRead) -> Result<FastaRecord, Report> {
  let reader = FastaReader::new(Box::new(reader));
  read_one_fasta_from_fasta_reader(reader)
}

pub fn read_one_fasta_from_fasta_reader(mut reader: FastaReader) -> Result<FastaRecord, Report> {
  let Some(record) = reader.next().transpose()? else {
    return make_error!("Expected exactly one FASTA record, but found none");
  };
  if record.seq.is_empty() {
    return make_error!("Sequence is empty, but a non-empty sequence was expected");
  }
  Ok(record)
}

// Writes sequences into given fasta file
#[must_use = "call `finish` after the last write, to complete the output and report its errors"]
pub struct FastaWriter {
  writer: OutputWriter,
}

impl FastaWriter {
  pub const fn new(writer: OutputWriter) -> Self {
    Self { writer }
  }

  pub fn from_path(filepath: impl AsRef<Path>) -> Result<Self, Report> {
    Ok(Self::new(create_file_or_stdout(filepath)?))
  }

  pub fn write(&mut self, seq_name: &str, seq: &str, is_reverse_complement: bool) -> Result<(), Report> {
    let seq_name = if is_reverse_complement {
      format!("{seq_name}{REVERSE_COMPLEMENT_SUFFIX}")
    } else {
      seq_name.to_owned()
    };

    write!(self.writer, ">{seq_name}\n{seq}\n")?;
    Ok(())
  }

  /// Write the buffered data, and report the errors of writing it
  pub fn finish(self) -> Result<(), Report> {
    self.writer.finish()
  }
}

#[derive(Clone, Debug, Serialize)]
struct OutputTranslationsTemplateContext<'a> {
  cds: &'a str,
}

pub type FastaPeptideWritersMap = BTreeMap<String, FastaWriter>;

/// Writes peptides, each into a separate fasta file
#[must_use = "call `finish` after the last write, to complete the output and report its errors"]
pub struct FastaPeptideWriter {
  writers: FastaPeptideWritersMap,
}

impl FastaPeptideWriter {
  pub fn new(gene_map: &GeneMap, output_translations: impl AsRef<str>) -> Result<Self, Report> {
    let output_translations = output_translations.as_ref();

    let mut tt = TinyTemplate::new();
    tt.add_template("output_translations", output_translations)
      .wrap_err_with(|| format!("When parsing template: {output_translations}"))?;

    let writers = gene_map
      .iter_cdses()
      .map(|cds| -> Result<_, Report> {
        let template_context = OutputTranslationsTemplateContext { cds: &cds.name };
        let rendered_path = tt
          .render("output_translations", &template_context)
          .wrap_err_with(|| format!("When rendering output translations path template: '{output_translations}', using context: {template_context:?}"))?;
        let out_gene_fasta_path = PathBuf::from_str(&rendered_path).wrap_err_with(|| format!("Invalid output translations path: '{rendered_path}'"))?;
        trace!("Creating fasta writer to file '{}'", out_gene_fasta_path.display());
        let writer = FastaWriter::from_path(&out_gene_fasta_path)?;
        Ok((cds.name.clone(), writer))
      })
      .collect::<Result<FastaPeptideWritersMap, Report>>()?;

    Ok(Self { writers })
  }

  pub fn write(&mut self, seq_name: &str, translation: &CdsTranslation) -> Result<(), Report> {
    match self.writers.get_mut(&translation.name) {
      None => make_internal_error!("Fasta file writer not found for gene '{}'", &translation.name),
      Some(writer) => writer.write(seq_name, &from_aa_seq(&translation.seq), false),
    }
  }

  /// Write the buffered data of every file, also when another file fails, and report the errors of all files
  pub fn finish(self) -> Result<(), Report> {
    join_errors(
      self
        .writers
        .into_values()
        .map(FastaWriter::finish)
        .filter_map(Result::err),
    )
  }
}

pub fn parse_fasta_header(header: &str) -> (String, String) {
  header.split_once(' ').map_or_else(
    || (header.to_owned(), String::new()),
    |(seqid, desc)| (seqid.to_owned(), desc.to_owned()),
  )
}

/// Return the name of a sequence, or, for a sequence without a name, a name made from its index in the input, such as
/// `unnamed-0`
///
/// A FASTA header line can be empty, while GFF3, the GenBank feature table and the tree need a non-empty identifier for
/// each sequence. The index tells the sequences without a name apart, and links each generated name to the `index` of
/// the other outputs.
pub fn seq_name_or_generated(seq_name: &str, index: usize) -> String {
  if seq_name.is_empty() {
    format!("unnamed-{index}")
  } else {
    seq_name.to_owned()
  }
}

#[cfg(test)]
mod tests {
  use crate::assert_error;
  use crate::io::fasta::{FastaInput, FastaReader, seq_name_or_generated};
  use pretty_assertions::assert_eq;
  use rstest::rstest;

  #[rstest]
  fn test_fasta_reader_fail_on_non_fasta() {
    let data = "This is not a valid FASTA string.\nIt is not empty, and not entirely whitespace\nbut does not contain 'greater than' character.\n";
    assert_error!(helpers::try_read_all(data), "Expected character '>' at record start.");
  }

  #[rustfmt::skip]
  #[rstest]
  #[case::empty(                         "",                              &[]                                    )]
  #[case::blank_lines_only(              "\n \n \n\n",                    &[]                                    )]
  #[case::single_record(                 ">seq1\nATCG\n",                 &[("seq1", "ATCG")]                    )]
  #[case::leading_blank_lines(           "\n\n\n>seq1\nATCG\n",           &[("seq1", "ATCG")]                    )]
  #[case::no_trailing_newline(           ">seq1\nATCG",                   &[("seq1", "ATCG")]                    )]
  #[case::blank_lines_between_records(   "\n>a\n\nAC\n\n\n>b\nGCTA\n\n",  &[("a", "AC"), ("b", "GCTA")]          )]
  #[case::header_without_sequence(       ">a\nAC\n>b\n>c\nGG",            &[("a", "AC"), ("b", ""), ("c", "GG")] )]
  #[case::last_header_without_sequence(  ">a\nAC\n>b",                    &[("a", "AC"), ("b", "")]              )]
  #[case::unnamed_first_record(          ">\nACGT\n>b\nTT\n",             &[("", "ACGT"), ("b", "TT")]           )]
  #[case::unnamed_empty_first_record(    ">\n>b\nTT\n",                   &[("", ""), ("b", "TT")]               )]
  #[case::crlf_line_ends(                ">a d\r\nAC\r\nGT\r\n>b\r\nTT\r\n", &[("a d", "ACGT"), ("b", "TT")]   )]
  #[case::byte_order_mark(               "\u{feff}>a\nACGT\n",           &[("a", "ACGT")]                       )]
  #[case::unicode_blank_line(            "\u{a0}\n>a\nACGT\n",             &[("a", "ACGT")]                       )]
  #[case::lowercase_sequence(            ">a\nacgt\nAc*n\n",               &[("a", "ACGTAC*N")]                   )]
  #[trace]
  fn test_fasta_reader_reads_records(#[case] data: &str, #[case] expected: &[(&str, &str)]) {
    assert_eq!(helpers::records(expected), helpers::read_all(data));
  }

  #[rustfmt::skip]
  #[rstest]
  #[case::before_first_record(       "\n;meta\n\n;more meta\n>a\nACGT\n",   &[("a", "ACGT")]               )]
  #[case::inside_record(             ">a\nAC\n;note\nGT\n",                 &[("a", "ACGT")]               )]
  #[case::between_records(           ">a\nACGT\n;meta\n>b\nTTTT\n",         &[("a", "ACGT"), ("b", "TTTT")])]
  #[case::comments_only(             ";meta\n;more meta\n",                 &[]                            )]
  #[case::semicolon_inside_seq_line( ">a\nAC;GT\n",                         &[("a", "ACGT")]               )]
  #[case::hash_before_first_record(  "#meta\n>a\nACGT\n",                   &[("a", "ACGT")]               )]
  #[case::hash_inside_record(        ">a\nAC\n#note\nGT\n",                 &[("a", "ACGT")]               )]
  #[trace]
  fn test_fasta_reader_skips_comment_lines(#[case] data: &str, #[case] expected: &[(&str, &str)]) {
    assert_eq!(helpers::records(expected), helpers::read_all(data));
  }

  #[rstest]
  fn test_fasta_reader_reads_each_file_from_its_start() {
    let reader = FastaReader::from_inputs(vec![
      FastaInput::new(Box::new(&b"\xEF\xBB\xBF>a\nAC"[..]), "file 'a.fasta'"),
      FastaInput::new(Box::new(&b"\xEF\xBB\xBF;meta\n>b\nTT\n"[..]), "file 'b.fasta'"),
    ]);
    let records = reader.collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(helpers::records(&[("a", "AC"), ("b", "TT")]), records);
  }

  #[rstest]
  fn test_fasta_reader_rejects_invalid_utf8_with_file_and_line() {
    let reader = FastaReader::from_inputs(vec![
      FastaInput::new(Box::new(&b">a\nAC\n"[..]), "file 'a.fasta'"),
      FastaInput::new(Box::new(&b">b\nTT\n>c \xff\nGG\n"[..]), "file 'b.fasta'"),
    ]);
    assert_error!(
      reader.collect::<Result<Vec<_>, _>>(),
      "Line 3 of file 'b.fasta' is not valid UTF-8 text. Convert the input to UTF-8, for example with 'iconv -f <encoding of the input> -t UTF-8'"
    );
  }

  #[rustfmt::skip]
  #[rstest]
  #[case::named(   ("OY754687", 3), "OY754687" )]
  #[case::unnamed( ("",         3), "unnamed-3")]
  #[trace]
  fn test_seq_name_or_generated(#[case] (seq_name, index): (&str, usize), #[case] expected: &str) {
    assert_eq!(expected, seq_name_or_generated(seq_name, index));
  }

  mod helpers {
    use crate::io::fasta::{FastaReader, FastaRecord};
    use crate::o;
    use eyre::Report;
    use itertools::Itertools;

    pub fn read_all(data: &str) -> Vec<FastaRecord> {
      try_read_all(data).unwrap()
    }

    pub fn try_read_all(data: &str) -> Result<Vec<FastaRecord>, Report> {
      FastaReader::from_str(&data)?.collect()
    }

    /// Records with the given names and sequences, indexed in input order
    pub fn records(names_and_seqs: &[(&str, &str)]) -> Vec<FastaRecord> {
      names_and_seqs
        .iter()
        .enumerate()
        .map(|(index, (seq_name, seq))| FastaRecord {
          seq_name: o!(*seq_name),
          seq: o!(*seq),
          index,
        })
        .collect_vec()
    }
  }
}
