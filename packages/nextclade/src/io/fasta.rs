use crate::alphabet::aa::from_aa_seq;
use crate::constants::REVERSE_COMPLEMENT_SUFFIX;
use crate::gene::gene_map::GeneMap;
use crate::io::compression::Decompressor;
use crate::io::concat::Concat;
use crate::io::file::{OutputWriter, create_file_or_stdout, open_file_or_stdin, open_stdin};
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
use tinytemplate::TinyTemplate;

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

/// Reader of FASTA records, from one or several concatenated files
///
/// Yields every record of the input in order, also a record without a name or without a sequence, and ends at the
/// end of the input or after the first error.
///
/// Skips blank lines and comment lines, which start with `;` or `#`, everywhere in the input. Comment lines carry
/// metadata about the file and never carry sequence data.
pub struct FastaReader<'a> {
  reader: Box<dyn BufRead + 'a>,
  line: String,
  index: usize,
  failed: bool,
}

impl<'a> FastaReader<'a> {
  pub fn new(reader: Box<dyn BufRead + 'a>) -> Self {
    Self {
      reader,
      line: String::new(),
      index: 0,
      failed: false,
    }
  }

  pub fn from_str(contents: &'a impl AsRef<str>) -> Result<Self, Report> {
    let reader = contents.as_ref().as_bytes();
    Ok(Self::new(Box::new(reader)))
  }

  pub fn from_str_and_path(contents: &'static str, filepath: impl AsRef<Path>) -> Result<Self, Report> {
    let decompressor = Decompressor::from_str_and_path(contents, filepath)?;
    let reader = BufReader::new(decompressor);
    Ok(Self::new(Box::new(reader)))
  }

  pub fn from_path(filepath: impl AsRef<Path>) -> Result<Self, Report> {
    Self::from_paths(&[filepath])
  }

  /// Reads multiple files sequentially given a set of paths
  pub fn from_paths<P: AsRef<Path>>(filepaths: &[P]) -> Result<Self, Report> {
    if filepaths.is_empty() {
      info!("Reading input fasta from standard input");
      return Ok(Self::new(open_stdin()?));
    }

    let readers: Vec<Box<dyn BufRead + 'a>> = filepaths
      .iter()
      .map(|filepath| -> Result<Box<dyn BufRead + 'a>, Report> { open_file_or_stdin(Some(&filepath)) })
      .collect::<Result<Vec<Box<dyn BufRead + 'a>>, Report>>()?;

    let concat = Concat::with_delimiter(readers.into_iter(), Some(b"\n".to_vec()));
    let concat_buf = BufReader::new(concat);

    Ok(Self::new(Box::new(concat_buf)))
  }

  /// Read the next record, or return `None` at the end of the input
  #[allow(clippy::string_slice)]
  fn read_next(&mut self) -> Result<Option<FastaRecord>, Report> {
    if self.line.is_empty() {
      loop {
        self.line.clear();

        let n_bytes = self.reader.read_line(&mut self.line)?;
        if n_bytes == 0 {
          return Ok(None);
        }

        if !self.line.trim_end().is_empty() && !is_comment_line(&self.line) {
          break;
        }
      }
    }

    if !self.line.starts_with('>') {
      return make_error!("Expected character '>' at record start.");
    }

    let mut record = FastaRecord {
      seq_name: self.line[1..].trim().to_owned(),
      seq: String::new(),
      index: self.index,
    };

    loop {
      self.line.clear();
      self.reader.read_line(&mut self.line)?;
      if self.line.is_empty() || self.line.starts_with('>') {
        break;
      }

      if is_comment_line(&self.line) {
        continue;
      }

      push_sequence_fragment(&mut record.seq, self.line.trim_end());
    }

    self.index += 1;

    Ok(Some(record))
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

/// Check whether the line is a comment line: `;` as in the original (Pearson) FASTA format, or `#` as in the readers
/// of the FASTA programs
fn is_comment_line(line: &str) -> bool {
  line.starts_with([';', '#'])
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

#[cfg(test)]
mod tests {
  use crate::assert_error;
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
