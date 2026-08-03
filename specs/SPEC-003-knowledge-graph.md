# SPEC-003 — Knowledge Graph

## Status

Draft

## Version

0.1

## Objective

Define the architecture of the Knowledge Graph, the central knowledge model of AthenaOS.

The Knowledge Graph is the source of truth for all educational reasoning.

It does not represent documents.

It represents knowledge.

Every lesson, question, evaluation and learning path originates from this graph.

---

# Philosophy

Books are not knowledge.

Books contain evidence of knowledge.

The Knowledge Graph exists independently of any specific document.

Knowledge Sources simply contribute evidence that supports concepts.

Example:

```text
Knowledge Sources

├── Clean Architecture
├── Learning Domain-Driven Design
└── Patterns of Enterprise Application Architecture

                │
                ▼

        Repository Pattern

                │
                ▼

        Knowledge Graph
```

The same concept may appear in multiple books without being duplicated.

---

# Design Principles

The Knowledge Graph must be:

- Explainable
- Traceable
- Extensible
- Independent
- Deterministic

Knowledge never exists without evidence.

Every relationship must be understandable.

---

# Core Entity

The primary node of the graph is the **Concept**.

A Concept is defined as:

> The smallest unit of knowledge that a student can learn, practice, master and teach.

A Concept is **not**:

- A paragraph
- A page
- A chapter
- A document

Examples:

- Repository Pattern
- Dependency Injection
- Binary Search
- Newton's Second Law
- Supply and Demand

---

# Concept Structure

Each Concept contains:

```text
Concept

- id
- name
- description
- aliases
- evidence[]
- created_at
- updated_at
```

Concepts contain knowledge.

They do not contain educational progress.

---

# Evidence

Knowledge must always be traceable back to its origin.

Every Concept may contain one or more Evidence objects.

Example:

```text
Concept

Repository Pattern

↓

Evidence

Book:
Clean Architecture

Chapter:
12

Page:
211

Fragment:
"The Repository mediates..."
```

Each Evidence contains:

- Knowledge Source
- Chapter
- Page
- Fragment
- Author

Evidence is immutable.

Removing a Knowledge Source removes only its evidence.

The Concept remains if other evidence still exists.

---

# Graph Relationships

Concepts may be connected through multiple relationship types.

Supported relationships:

- requires
- extends
- contradicts
- implements
- example_of
- part_of
- similar_to
- alternative_to

Relationships represent semantic meaning.

They are independent from educational progress.

---

# Relationship Weight

Relationships contain a weight.

Example:

```text
Repository Pattern

↓

related_to (92%)

↓

Unit of Work
```

Weights express the strength of the relationship.

Future versions may automatically refine these values.

---

# Relationship Direction

Relationships are directional.

Example:

```text
Dependency Injection

↓

requires

↓

Interfaces
```

AthenaOS must also support reverse traversal.

Example:

```
Interfaces

↓

Required By

↓

Dependency Injection
```

The graph must allow navigation in both directions.

---

# Concept Identity

A Concept exists independently from any Course.

Future architecture:

```text
Global Concept

↓

Referenced by

↓

Course A

Course B

Course C
```

For MVP, Courses reference Concepts.

Concepts remain globally unique whenever possible.

---

# Course Relationship

Courses organize knowledge.

They do not own knowledge.

Example:

```text
Backend Architecture

↓

Repository Pattern

↓

Dependency Injection
```

The same Concept may appear in multiple Courses.

Student mastery is shared across Courses.

---

# Knowledge Sources

Knowledge Sources never belong to the graph.

They reference Concepts through Evidence.

Example:

```text
Knowledge Source

↓

Evidence

↓

Concept
```

This separation guarantees that knowledge survives even when sources change.

---

# Concept Updates

If a Knowledge Source changes:

AthenaOS updates only affected Concepts.

The entire graph is never rebuilt unnecessarily.

---

# Graph Persistence

The MVP stores the Knowledge Graph using SQLite.

No graph database is required.

The persistence layer must support at least:

- Concepts
- Relationships
- Evidence
- References

Future versions may migrate to dedicated graph databases if necessary.

---

# Graph Scale

The architecture should comfortably support at least:

```text
100,000 Concepts
```

Performance must remain acceptable for graph traversal and concept lookup.

---

# Graph Navigation

The graph must support queries such as:

- Show prerequisites
- Show related concepts
- Show alternative concepts
- Show examples
- Show evidence
- Show dependency paths

Example:

```text
Repository Pattern

↓

Prerequisites

↓

Interfaces

↓

Dependency Injection
```

---

# Learning Separation

The Knowledge Graph stores knowledge only.

Educational entities remain outside the graph.

Examples:

- Lessons
- Activities
- Questions
- Student Profile
- Exams

These entities reference Concepts.

Example:

```text
Lesson

↓

Concept A

Concept B

Concept C
```

The graph remains stable while educational content evolves.

---

# Student Mastery

Knowledge mastery does not belong to Concepts.

It belongs to the Student.

Example:

```text
Student

↓

Repository Pattern

↓

Mastery

82%
```

Each student has an independent mastery level.

Mastery is configurable.

Default mastery threshold should be configurable by the user.

Mastery may both increase and decrease over time.

Knowledge can be forgotten.

---

# Question Model

Questions are not permanently stored.

Instead, they are generated dynamically from:

- Concepts
- Evidence
- Learning Objectives
- Previous Student Performance

This prevents memorization.

Each lesson becomes unique.

Question difficulty belongs to the Question itself, not to the Concept.

Example:

```text
Concept

Repository Pattern

↓

Generated Question

Difficulty: 82
```

---

# Question Attempts

Every generated question creates an Attempt.

Attempts are permanently stored.

Example:

```text
Attempt

↓

Question

↓

Student Answer

↓

Correct

↓

Response Time

↓

Timestamp
```

Attempts are used to calculate mastery.

---

# Lesson Generation

Lessons do not store questions.

Lessons define a learning plan.

Example:

```text
Lesson

Estimated Duration:
15 minutes

Target Concepts:

- Repository Pattern
- Dependency Injection

Review Concepts:

- Interfaces
- SOLID
```

Questions are generated when the Lesson starts.

---

# Learning Path

The Knowledge Graph provides prerequisites.

The Professor uses those prerequisites to generate personalized learning paths.

Example:

```text
Interfaces

↓

Dependency Injection

↓

Repository Pattern

↓

Unit of Work
```

Students cannot progress efficiently without mastering prerequisites.

---

# Spaced Repetition

The Knowledge Graph does not manage spaced repetition.

Instead, it exposes the relationships required by the learning engine.

Future engines decide:

- When to review
- Which concepts to review
- Which prerequisites require reinforcement

---

# Relationship Generation

Relationships are initially generated automatically during import.

The user may manually edit relationships afterwards.

Final authority belongs to the user.

This allows continuous improvement of the graph.

---

# Knowledge Queries

The graph must support queries including:

- Pending Concepts
- Mastered Concepts
- Non-Mastered Concepts
- Related Concepts
- Prerequisite Chains
- Learning Paths
- All Concepts within a Course

---

# Architecture Overview

```text
Knowledge Sources

        │

        ▼

Evidence

        │

        ▼

Concepts

        │

        ▼

Knowledge Graph

        │

        ▼

Professor

        │

        ▼

Lesson

        │

        ▼

Generated Questions

        │

        ▼

Student Attempts

        │

        ▼

Mastery
```

---

# Design Principles

The Knowledge Graph must satisfy the following principles.

## Knowledge First

Knowledge exists independently of educational activities.

---

## Traceability

Every Concept must be traceable back to one or more Knowledge Sources.

---

## Separation of Concerns

Educational content must never be embedded inside the graph.

The graph stores knowledge.

The Professor teaches knowledge.

The Student learns knowledge.

---

## Extensibility

New relationship types, concept metadata and evidence formats must be introducible without redesigning the graph.

---

## Explainability

Every explanation generated by AthenaOS must be backed by one or more Evidence objects.

The Professor never invents information.

---

# Success Criteria

The Knowledge Graph is considered successful when:

- Knowledge is represented independently from documents.
- Every Concept is backed by traceable Evidence.
- Relationships model semantic knowledge rather than educational state.
- Educational entities reference the graph without modifying it.
- Student mastery remains independent from the knowledge model.
- The graph supports personalized learning paths through prerequisite relationships.
- The architecture scales to at least 100,000 Concepts while remaining extensible for future graph engines.
