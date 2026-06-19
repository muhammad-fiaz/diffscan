# CLI Usage

DiffScan provides a command-line interface with multiple modes for analyzing, comparing, and managing your file systems.

## Direct File Comparison

Compare multiple files side-by-side to assess their similarity metrics:

```bash
diffscan compare report-v1.docx report-v2.docx
```

## Folder Comparison

Generate a full report of differences (added, removed, modified, and unchanged files) between a source and a target folder:

```bash
diffscan folder /path/to/old /path/to/new
```

## Exact Duplicate Detection

Scan folders recursively to identify sets of duplicate files with identical contents:

```bash
diffscan duplicates /path/to/scan
```

## Fuzzy Similarity Scanning

Scan directories to locate files that have similar content matching a similarity threshold (e.g. 90% or higher):

```bash
diffscan similar --similarity 90.0 /path/to/scan
```

## Hash Computation

Calculate multiple cryptographic digests for one or more files in a single pass:

```bash
diffscan hash --algos md5,sha256,blake3 file.zip
```

## Result Exporting

Export your scanner outcomes to various formats:

```bash
diffscan scan --json report.json --html report.html /path/to/scan
```
