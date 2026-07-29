# SPEC-002 — Knowledge Import Pipeline

## Status

Draft

## Version

0.1

## Objective

Define the complete import pipeline responsible for transforming raw knowledge sources into structured knowledge that can be taught by AthenaOS.

This specification defines every step from the moment a user adds a document to AthenaOS until it becomes available for study.

Unlike SPEC-001, which defines the domain model, this specification defines the execution flow.

---

# Import Philosophy

Importing a document is not simply indexing text.

It is the process of transforming human knowledge into a structured educational model.

Every imported source must eventually become:

- Concepts
- Learning Objectives
- Learning Activities
- Knowledge Graph Relationships
- Educational Evidence

Only after this process finishes successfully can the Professor teach the content.

---

# 1. Workspace

AthenaOS manages its own workspace.

Example:

```text
athena/

├── courses/
│
├── database/
│
├── cache/
│
├── logs/
│
├── config/
│
└── models/
```

Every imported course lives inside the `courses` directory.

---

# 2. Course Structure

Each folder inside `courses/` represents a Course.

Example:

```text
courses/

├── Backend Architecture/
│   ├── Clean Architecture.pdf
│   ├── Learning DDD.pdf
│   └── PoEAA.pdf
│
├── Philosophy/
│   ├── Republic.pdf
│   └── Meditations.pdf
```

The user only needs to copy supported documents into a course folder.

AthenaOS automatically discovers them.

---

# 3. Import Trigger

For MVP, imports are initiated through the TUI.

The user selects one or more Courses to import.

AthenaOS scans the selected course directory and creates the required import jobs.

Future versions may support:

- CLI
- Drag & Drop
- Automatic folder watching

---

# 4. ImportJob

Every Knowledge Source generates an ImportJob.

The ImportJob is responsible for coordinating the entire import process.

Example model:

```text
ImportJob

- id
- course_id
- knowledge_source_id
- state
- progress
- current_stage
- last_checkpoint
- created_at
- updated_at
```

ImportJob does not execute business logic.

It only coordinates execution and tracks progress.

---

# 5. Import State Machine

Each ImportJob follows a deterministic state machine.

```text
Pending

↓

Queued

↓

Importing

↓

Parsing

↓

Extracting Chapters

↓

Extracting Concepts

↓

Generating Objectives

↓

Generating Activities

↓

Building Knowledge Graph

↓

Completed
```

Additional states:

```text
Paused

Failed

Cancelled
```

State transitions must always be persisted.

---

# 6. File Validation

Before processing begins AthenaOS validates the source.

Validation rules:

## Supported Extension

Allowed formats:

- PDF
- Markdown
- TXT
- DOCX

Unsupported formats immediately fail.

Example:

```text
Import failed.

Reason:
Unsupported file extension.
```

---

## File Exists

If the source file does not exist:

```text
Import failed.

Reason:
File not found.
```

---

## Duplicate Detection

AthenaOS checks whether the source has already been imported.

Primary strategy:

- Content hash

If a duplicate is detected:

```text
Warning.

Knowledge source already exists.
```

The user decides whether to continue.

---

# 7. Import Queue

Imports are processed through a FIFO queue.

Characteristics:

- First In, First Out
- Pausable
- Resumable

Future versions may introduce priorities.

---

# 8. Pipeline Architecture

The import pipeline is composed of independent processing stages.

Each stage has one responsibility.

Every stage:

- Receives an ImportContext
- Produces an updated ImportContext
- Persists a checkpoint
- Returns control to the pipeline

General architecture:

```text
ImportJob

↓

Pipeline

↓

ParseStage

↓

ChapterDetectionStage

↓

ConceptExtractionStage

↓

ConceptMergeStage

↓

ObjectiveGenerationStage

↓

ActivityGenerationStage

↓

KnowledgeGraphStage
```

Stages should remain independent.

New stages can be added without modifying existing ones.

---

# 9. Processing Stages

## ParseStage

### Input

Knowledge Source

### Responsibilities

- Read document
- Extract raw text
- Extract metadata
- Normalize content

### Output

```text
RawDocument
```

---

## ChapterDetectionStage

### Input

RawDocument

### Responsibilities

- Detect chapters
- Detect sections
- Preserve hierarchy

### Output

```text
Chapter Collection
```

---

## ConceptExtractionStage

### Input

Chapter Collection

### Responsibilities

- Extract concepts
- Detect prerequisites
- Detect relationships
- Estimate importance

### Output

```text
Concept Collection
```

---

## ConceptMergeStage

### Input

Concept Collection

### Responsibilities

- Detect duplicated concepts
- Merge equivalent concepts
- Preserve evidence

### Output

```text
Unified Concepts
```

---

## ObjectiveGenerationStage

### Input

Unified Concepts

### Responsibilities

Generate learning objectives.

Example:

```text
Understand Dependency Injection.

Explain Repository Pattern.

Apply CQRS.
```

---

## ActivityGenerationStage

### Input

Learning Objectives

### Responsibilities

Generate educational activities.

Examples:

- Flashcards
- Open Questions
- Multiple Choice
- Explain in your own words
- Case Studies
- Code Review
- Practical Exercises

---

## KnowledgeGraphStage

### Input

Entire processed curriculum.

### Responsibilities

- Build relationships
- Connect concepts
- Persist graph

### Output

```text
Knowledge Graph
```

---

# 10. Incremental Checkpoints

Every completed stage immediately persists its results.

Example:

```text
Parse ✓

Persist ✓

↓

Chapter Detection ✓

Persist ✓

↓

Concept Extraction ✓

Persist ✓
```

No stage should depend on a final save operation.

---

# 11. Recovery

If AthenaOS closes unexpectedly:

- Application crash
- Power loss
- Operating system shutdown

The ImportJob resumes from the last successful checkpoint.

Example:

```text
Last completed stage:

Concept Extraction

Resuming...
```

Previously completed work is never repeated.

---

# 12. Configurable Processing

The processing pipeline is configurable according to the user's hardware.

Configuration examples:

```text
Workers: 1
```

```text
Workers: 4
```

```text
Workers: 8
```

Factors:

- CPU cores
- Available RAM
- GPU availability
- Local AI model requirements

Higher worker counts increase throughput but also increase resource consumption.

AthenaOS should provide sensible default values.

---

# 13. Progress Visualization

During import the TUI displays real-time progress.

Example:

```text
Importing

████████████░░░░░░

63%

Stage:
Extracting Concepts

Current Chapter:
15 / 22

Current Concept:
Repository Pattern

Estimated Remaining:
2m 18s
```

The objective is to make the import process transparent.

---

# 14. Logging

Every ImportJob generates its own log.

Example:

```text
logs/

import-job-001.log

import-job-002.log
```

Log levels:

- INFO
- WARN
- ERROR
- DEBUG

Logs should allow complete reconstruction of an import execution.

---

# 15. Import Result

A successful import concludes with a summary.

Example:

```text
✓ Knowledge source indexed successfully.

Course:
Backend Architecture

Knowledge Source:
Clean Architecture

20 Chapters

184 Concepts

96 Learning Objectives

742 Learning Activities

Ready to study.
```

---

# 16. Design Principles

The import pipeline must satisfy the following principles.

## Deterministic

The same source should always generate the same structured knowledge.

---

## Recoverable

No work should be lost due to failures.

---

## Extensible

New processing stages must be insertable without redesigning the pipeline.

Examples:

- OCRStage
- ImageAnalysisStage
- DiagramExtractionStage
- VideoTranscriptStage

---

## Observable

Every stage should expose:

- Current state
- Progress
- Logs
- Estimated remaining time

---

## Independent

Each stage owns a single responsibility.

Communication occurs only through the ImportContext.

---

# Success Criteria

The import pipeline is considered successful when:

- Every valid Knowledge Source is transformed into structured knowledge.
- Processing can be paused and resumed safely.
- Progress is observable in real time.
- Failures never discard completed work.
- New processing stages can be added without modifying existing ones.
- The generated knowledge is immediately available for curriculum generation and study.
