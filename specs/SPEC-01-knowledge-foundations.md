# SPEC-001 — Knowledge Foundation & Curriculum Architecture

## Status

Draft

## Version

0.1

## Objective

Define the foundations of AthenaOS knowledge modeling.

This specification establishes how AthenaOS transforms raw learning material into structured knowledge that can be taught, evaluated and mastered.

The goal is not to model documents.

The goal is to model knowledge.

# 1. Knowledge Sources

## 1.1 Supported Formats (V1)

AthenaOS V1 will support the following knowledge source formats:

- PDF
- Markdown (`.md`)
- Plain Text (`.txt`)
- DOCX (`.docx`)

Future support:

- HTML
- EPUB
- Git repositories
- Other educational formats

# 1.2 Course Entity

AthenaOS will contain a first-class `Course` entity.

A course represents a learning domain created by the user.

Examples:

Course

├── Philosophy
│
├── Backend Architecture
│
├── AWS Cloud
│
└── Rust Programming

A course is not necessarily tied to a formal educational structure.

It represents a knowledge area the user wants to master.

# 1.3 Knowledge Organization

AthenaOS will not assume a strict folder hierarchy.

The system will avoid deeply nested knowledge structures in V1.

Organization will be handled through:

Workspace

↓

Course

↓

Knowledge Sources

Example:

Workspace

└── Programming

├── Rust Course

│
├── The Rust Book.pdf
│
└── Rust Patterns.md

└── Philosophy

├── Stoicism

│
├── Meditations.pdf
│
└── Epictetus Notes.md

# 1.4 Knowledge Source Metadata

Every Knowledge Source can contain metadata.

Examples:

- Author
- Language
- Level
- Publication date
- Category
- Publisher

Important:

The source language does not determine the AthenaOS response language.

Example:

A user can import:

Clean Architecture.pdf

Language:
English

and configure AthenaOS to teach in:

Spanish

# 2. Knowledge Source Importation

## 2.1 File Storage Strategy

V1 will not copy imported files.

AthenaOS will store:

- Original file path
- File metadata
- Content hash
- Processing status

The source of truth remains the original file.

# 2.2 Missing Files

If a previously imported file no longer exists:

AthenaOS must detect the missing source.

Possible actions:

File not found.

Options:

[1] Locate new file path
[2] Remove knowledge source
[3] Cancel

The extracted knowledge remains stored until the user decides.

# 2.3 Change Detection

AthenaOS will detect source changes using:

- Last modification date
- File size
- Content hash

If a source changes:

Knowledge source modified.

Re-index required.

# 2.4 Duplicate Detection

Duplicate knowledge sources must be prevented.

Detection strategy:

Primary:

- Content hash

Secondary:

- Similar content analysis

The system must avoid duplicated concepts caused by importing multiple sources that explain the same knowledge.

# 3. Parsing

## 3.1 Scanned Documents

OCR is not part of V1.

If AthenaOS cannot extract readable text:

Import failed.

Reason:
No readable text detected.

Suggestion:
Use a document with selectable text.

Future:

- OCR support
- Image understanding

# 3.2 Images

Images are ignored in V1.

Future:

Images may become knowledge evidence.

Examples:

- Architecture diagrams
- Historical images
- Technical illustrations

# 3.3 Tables

Tables are processed as text when possible.

If extraction fails:

The table is ignored and reported.

Future:

Tables may become structured knowledge objects.

# 3.4 Code Blocks

Code blocks are treated as text in V1.

Future:

Code blocks may become executable learning activities.

Examples:

- Code review
- Refactoring exercises
- Debugging challenges

# 3.5 Diagrams

Diagrams are ignored in V1.

Future:

Diagrams may become visual learning evidence.

# 4. Chapter Detection

Chapter detection will use a hybrid strategy.

Sources:

- Table of Contents
- Regex patterns
- LLM analysis

Example:

Chapter 1
Introduction

Chapter 2
Entities

The system combines structural detection with semantic analysis.

# 5. Concept Extraction

## 5.1 Concept Model

The extracted concept model contains:

Concept

Name
Description
Importance
Prerequisites
Relationships
Difficulty Score
Evidence

# 5.2 Concept Independence

Concepts do not belong to books.

Books provide evidence about concepts.

Example:

Knowledge Sources

Clean Architecture
Learning Domain Driven Design
Patterns of Enterprise Application Architecture

        ↓

Concept

Repository Pattern

        ↓

Evidence

Clean Architecture - Chapter 12

Learning DDD - Chapter 4

PoEAA - Chapter 13

# 5.3 Concept Merging

When multiple sources describe the same concept:

AthenaOS attempts to merge them.

Example:

Repository Pattern

Source A explanation

Source B explanation

Source C explanation

The user can choose:

- Preferred explanation
- Combined explanation
- Source-specific explanation

# 5.4 Concept Identity

The system must determine whether two concepts represent the same knowledge unit.

Possible mechanisms:

- Semantic similarity
- Embeddings
- LLM validation
- User confirmation

The final authority belongs to the user.

# 6. Curriculum Builder

The Curriculum Builder transforms extracted knowledge into a learning system.

Pipeline:

Knowledge Source

    ↓

Chapters

    ↓

Concepts

    ↓

Learning Objectives

    ↓

Activities

    ↓

Questions

    ↓

Difficulty

    ↓

Knowledge Graph

# Difficulty System

Every concept receives a difficulty score:

Range:

1 - 100

This score will be used for:

- Learning progression
- Knowledge points
- Mastery calculation
- Adaptive curriculum

# 7. Processing States

Knowledge processing lifecycle:

Pending

↓

Importing

↓

Parsing

↓

Analyzing

↓

Extracting Concepts

↓

Building Graph

↓

Generating Activities

↓

Ready

# 8. Error Handling

## Ollama Failure

AthenaOS must persist progress incrementally.

Previous completed operations cannot be lost.

Example:

Parsing completed ✓

Concept extraction failed ✗

Resume from the last checkpoint.

## Memory Exhaustion

If available resources are insufficient:

AthenaOS should:

1. Stop current processing safely.
2. Persist progress.
3. Release AI resources.
4. Notify the user.

Example:

Processing paused.

Reason:
Insufficient memory.

Recommended:
Reduce parallel workers.

## Corrupted Documents

If a document cannot be processed:

Import failed.

Reason:
Invalid document format.

The user can remove or replace the source.

## Application Shutdown / Power Loss

AthenaOS must persist after every critical operation.

No long-running operation should depend on a final save.

# 9. Pipeline Execution Strategy

The processing pipeline will be configurable.

The execution mode depends on user hardware.

Factors:

- CPU
- RAM
- GPU availability
- Local AI model requirements

Example:

Low-end device:

Workers: 1

High-end device:

Workers: 8

Architecture:

Knowledge Import

    ↓

Job Queue

    ↓

Workers

    ↓

Checkpoint Persistence

    ↓

Final Knowledge Graph

The user may configure:

- Number of workers
- Maximum memory usage
- Processing priority

Default values should be automatically calculated.

# 10. Core Domain Entity: Concept

## Definition

A Concept is the smallest unit of knowledge that a student can:

- Learn
- Practice
- Apply
- Master
- Teach

A Concept is not:

- A paragraph
- A chapter
- A document section

A Concept represents an understandable and measurable knowledge unit.

# Concept Lifecycle

Unknown

↓

Recognized

↓

Understood

↓

Applied

↓

Mastered

↓

Able To Teach

# Concept Evidence

Every concept can have multiple evidences.

Example:

Concept:

Repository Pattern

Evidence:

Clean Architecture Chapter 12
Learning DDD Chapter 4
PoEAA Chapter 13

Evidence allows AthenaOS to:

- Explain concepts from different perspectives
- Compare authors
- Generate better activities
- Allow user preference selection

# Final Domain Model

Workspace

↓

Course

↓

Knowledge Sources

↓

Chapters

↓

Concepts

↓

Evidence

↓

Learning Objectives

↓

Activities

↓

Evaluation

↓

Student Knowledge Profile

# Success Criteria

AthenaOS succeeds when:

- Documents become structured knowledge.
- Knowledge becomes teachable.
- Learning becomes measurable.
- Mastery becomes observable.
