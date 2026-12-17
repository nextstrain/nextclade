use crate::cli::nextclade_cli::NextcladeRunOutputArgs;
use crate::cli::nextclade_loop::NextcladeRecord;
use crate::cli::stdout::{finish_outputs, write_output};
use eyre::Report;
use itertools::Itertools;
use log::{info, warn};
use nextclade::alphabet::nuc::from_nuc_seq;
use nextclade::analyze::recombination::params::RecombinationHmmParams;
use nextclade::analyze::virus_properties::PhenotypeAttrDesc;
use nextclade::gene::gene_map::GeneMap;
use nextclade::io::fasta::{FastaPeptideWriter, FastaRecord, FastaWriter};
use nextclade::io::genbank_tbl::GenbankTblFileWriter;
use nextclade::io::gff3_writer::Gff3FileWriter;
use nextclade::io::ndjson::NdjsonFileWriter;
use nextclade::io::nextclade_csv::NextcladeResultsCsvFileWriter;
use nextclade::io::nextclade_csv_column_config::CsvColumnConfig;
use nextclade::io::results_json::ResultsJsonWriter;
use nextclade::run::nextclade_wasm::AnalysisOutput;
use nextclade::run::params::NextcladeInputParams;
use nextclade::translate::translate_genes::Translation;
use nextclade::tree::tree::{AuspiceRefNodesDesc, CladeNodeAttrKeyDesc};
use nextclade::types::outputs::NextcladeOutputs;
use nextclade::utils::error::report_to_string;
use nextclade::utils::option::OptionMapRefFallible;
use std::collections::HashMap;

/// Writes output files, potentially preserving the initial order of records (same as in the inputs)
#[must_use = "call `finish` after the last write, to complete the output and report its errors"]
pub struct NextcladeOrderedWriter {
  fasta_writer: Option<FastaWriter>,
  fasta_peptide_writer: Option<FastaPeptideWriter>,
  output_json_writer: Option<ResultsJsonWriter>,
  output_ndjson_writer: Option<NdjsonFileWriter>,
  output_csv_writer: Option<NextcladeResultsCsvFileWriter>,
  output_tsv_writer: Option<NextcladeResultsCsvFileWriter>,
  output_gff_writer: Option<Gff3FileWriter>,
  output_tbl_writer: Option<GenbankTblFileWriter>,
  expected_index: usize,
  queue: HashMap<usize, NextcladeRecord>,
  in_order: bool,
}

impl NextcladeOrderedWriter {
  pub fn new(
    gene_map: &GeneMap,
    clade_node_attr_descs: &[CladeNodeAttrKeyDesc],
    phenotype_attr_key_desc: &[PhenotypeAttrDesc],
    ref_nodes: &AuspiceRefNodesDesc,
    recombination_params: Option<RecombinationHmmParams>,
    aa_motifs_keys: &[String],
    mutation_pattern_keys: &[String],
    csv_column_config: &CsvColumnConfig,
    output_params: &NextcladeRunOutputArgs,
    params: &NextcladeInputParams,
  ) -> Result<Self, Report> {
    let fasta_writer = output_params.output_fasta.map_ref_fallible(FastaWriter::from_path)?;

    let fasta_peptide_writer = output_params
      .output_translations
      .map_ref_fallible(|output_translations| FastaPeptideWriter::new(gene_map, output_translations))?;

    let output_json_writer = output_params.output_json.map_ref_fallible(|output_json| {
      ResultsJsonWriter::new(
        output_json,
        clade_node_attr_descs,
        phenotype_attr_key_desc,
        ref_nodes,
        recombination_params,
      )
    })?;

    let output_ndjson_writer = output_params.output_ndjson.map_ref_fallible(NdjsonFileWriter::new)?;

    let phenotype_attr_keys = phenotype_attr_key_desc
      .iter()
      .map(|desc| desc.name.clone())
      .collect_vec();

    let output_csv_writer = output_params.output_csv.map_ref_fallible(|output_csv| {
      NextcladeResultsCsvFileWriter::new(
        output_csv,
        b';',
        clade_node_attr_descs,
        &phenotype_attr_keys,
        ref_nodes,
        aa_motifs_keys,
        mutation_pattern_keys,
        recombination_params.is_some(),
        csv_column_config,
      )
    })?;

    let output_tsv_writer = output_params.output_tsv.map_ref_fallible(|output_tsv| {
      NextcladeResultsCsvFileWriter::new(
        output_tsv,
        b'\t',
        clade_node_attr_descs,
        &phenotype_attr_keys,
        ref_nodes,
        aa_motifs_keys,
        mutation_pattern_keys,
        recombination_params.is_some(),
        csv_column_config,
      )
    })?;

    let output_gff_writer = output_params
      .output_annotation_gff
      .map_ref_fallible(Gff3FileWriter::new)?;

    let output_tbl_writer = output_params
      .output_annotation_tbl
      .map_ref_fallible(GenbankTblFileWriter::new)?;

    Ok(Self {
      fasta_writer,
      fasta_peptide_writer,
      output_json_writer,
      output_ndjson_writer,
      output_csv_writer,
      output_tsv_writer,
      output_tbl_writer,
      output_gff_writer,
      expected_index: 0,
      queue: HashMap::<usize, NextcladeRecord>::new(),
      in_order: params.general.in_order,
    })
  }

  /// Whether any output is left. The writer drops an output to standard output when the reader closes it.
  pub const fn has_outputs(&self) -> bool {
    self.fasta_writer.is_some()
      || self.fasta_peptide_writer.is_some()
      || self.output_json_writer.is_some()
      || self.output_ndjson_writer.is_some()
      || self.output_csv_writer.is_some()
      || self.output_tsv_writer.is_some()
      || self.output_gff_writer.is_some()
      || self.output_tbl_writer.is_some()
  }

  pub fn write_ref(&mut self, ref_record: &FastaRecord, ref_translation: &Translation) -> Result<(), Report> {
    let FastaRecord { seq_name, seq, .. } = &ref_record;

    write_output(&mut self.fasta_writer, |writer| writer.write(seq_name, seq, false))?;
    write_output(&mut self.fasta_peptide_writer, |writer| {
      ref_translation
        .cdses()
        .try_for_each(|cds_tr| writer.write(seq_name, cds_tr))
    })
  }

  /// Writes output record into output files
  fn write_impl(&mut self, record: NextcladeRecord) -> Result<(), Report> {
    let NextcladeRecord {
      index,
      seq_name,
      outputs_or_err,
    } = record;

    match outputs_or_err {
      Ok(AnalysisOutput {
        query,
        translation,
        analysis_result,
        ..
      }) => {
        let NextcladeOutputs {
          warnings,
          is_reverse_complement,
          ..
        } = &analysis_result;

        write_output(&mut self.fasta_writer, |writer| {
          writer.write(&seq_name, &from_nuc_seq(&query), *is_reverse_complement)
        })?;

        write_output(&mut self.fasta_peptide_writer, |writer| {
          translation
            .cdses()
            .try_for_each(|cds_tr| writer.write(&seq_name, cds_tr))
        })?;

        for warning in warnings {
          info!("In sequence #{index} '{seq_name}': {}", warning.warning);
        }

        write_output(&mut self.output_csv_writer, |writer| writer.write(&analysis_result))?;
        write_output(&mut self.output_tsv_writer, |writer| writer.write(&analysis_result))?;
        write_output(&mut self.output_ndjson_writer, |writer| writer.write(&analysis_result))?;

        if let Some(output_json_writer) = &mut self.output_json_writer {
          output_json_writer.write(&analysis_result);
        }

        write_output(&mut self.output_gff_writer, |writer| {
          writer.write_genemap(
            &analysis_result.annotation,
            analysis_result.index,
            &analysis_result.seq_id,
            analysis_result.len_unaligned,
          )
        })?;

        write_output(&mut self.output_tbl_writer, |writer| {
          writer.write_genemap(&analysis_result.annotation)
        })?;
      }
      Err(report) => {
        let cause = report_to_string(&report);
        warn!(
          "In sequence #{index} '{seq_name}': {cause}. Note that this sequence will not be included in the results."
        );
        write_output(&mut self.output_csv_writer, |writer| {
          writer.write_nuc_error(index, &seq_name, &cause)
        })?;
        write_output(&mut self.output_tsv_writer, |writer| {
          writer.write_nuc_error(index, &seq_name, &cause)
        })?;
        write_output(&mut self.output_ndjson_writer, |writer| {
          writer.write_nuc_error(index, &seq_name, std::slice::from_ref(&cause))
        })?;
        if let Some(output_json_writer) = &mut self.output_json_writer {
          output_json_writer.write_nuc_error(index, &seq_name, std::slice::from_ref(&cause));
        }
      }
    }

    Ok(())
  }

  /// In in-order mode, writes all queued records with indices subsequent to the next expected index.
  /// On out-of-order mode, does nothing - the queue is always empty.
  fn write_queued_records(&mut self) -> Result<(), Report> {
    while let Some(record) = self.queue.remove(&self.expected_index) {
      self.write_impl(record)?;
      self.expected_index += 1;
    }
    Ok(())
  }

  /// Writes a record.
  ///
  /// In in-order mode, if one or more of the preceding records has not been written yet (according to the record index
  /// derived from order of records in the input files) then the current record is queued to be written at a later time.
  /// This ensures that the records in output files are in the same order as in the input files.
  ///
  /// In out-of-order mode, records are written as they come from worker threads. In this case the order in output files
  /// is not defined (due to differences in processing times between items, and thread scheduling between runs)
  pub fn write_record(&mut self, record: NextcladeRecord) -> Result<(), Report> {
    if !self.in_order {
      // Out-of-order mode: write immediately
      self.write_impl(record)?;
    } else {
      // In-order mode: check if the record has next expected index
      if record.index == self.expected_index {
        // If the record has next expected index, write it immediately
        self.write_impl(record)?;
        self.expected_index += 1;
      } else {
        // If the record has an unexpected index, queue it to write later
        self.queue.insert(record.index, record);
      }

      // Periodically try to write the queued records
      self.write_queued_records()?;
    }
    Ok(())
  }

  /// Finalizes output by writing all queued records and the buffered data of every output. Finishes every output,
  /// also when another output fails, and reports the errors of all outputs.
  pub fn finish(mut self) -> Result<(), Report> {
    let queued = self.write_queued_records();

    let Self {
      fasta_writer,
      fasta_peptide_writer,
      output_json_writer,
      output_ndjson_writer,
      output_csv_writer,
      output_tsv_writer,
      output_gff_writer,
      output_tbl_writer,
      ..
    } = self;

    finish_outputs([
      queued,
      fasta_writer.map_or(Ok(()), FastaWriter::finish),
      fasta_peptide_writer.map_or(Ok(()), FastaPeptideWriter::finish),
      output_json_writer.map_or(Ok(()), ResultsJsonWriter::finish),
      output_ndjson_writer.map_or(Ok(()), NdjsonFileWriter::finish),
      output_csv_writer.map_or(Ok(()), NextcladeResultsCsvFileWriter::finish),
      output_tsv_writer.map_or(Ok(()), NextcladeResultsCsvFileWriter::finish),
      output_gff_writer.map_or(Ok(()), Gff3FileWriter::finish),
      output_tbl_writer.map_or(Ok(()), GenbankTblFileWriter::finish),
    ])
  }
}
