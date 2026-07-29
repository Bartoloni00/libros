# AthenaOS

> Transform any collection of documents into a personal professor.

AthenaOS is an open-source learning operating system designed to help people achieve **true mastery** of any domain through active learning, continuous evaluation and spaced repetition.

Instead of passively reading books, AthenaOS builds a personalized curriculum from your own knowledge sources and guides you through lessons, exams and practical activities until concepts become long-term knowledge.

---

## Philosophy

Most AI assistants answer questions.

AthenaOS teaches.

The goal is not to finish a book.

The goal is to understand it deeply enough to explain it, apply it and remember it months later.

Knowledge is earned through practice.

---

## Core Principles

### Knowledge First

Every answer must originate from user-provided knowledge sources.

AthenaOS never invents information.

---

### Active Learning

Students learn by solving problems.

Instead of summarizing documents, AthenaOS continuously challenges the learner through different learning activities.

---

### Long-Term Mastery

Passing an exam is not enough.

AthenaOS measures whether knowledge survives over time.

---

### Adaptive Teaching

Every student learns differently.

AthenaOS continuously adjusts the learning plan according to performance.

---

### Explainability

Every correction must be traceable back to the original knowledge source.

---

# How it works

```
Knowledge Sources
        │
        ▼
 Curriculum Builder
        │
        ▼
 Knowledge Graph
        │
        ▼
 Personalized Curriculum
        │
        ▼
 Lessons
        │
        ▼
 Learning Activities
        │
        ▼
 Evaluation
        │
        ▼
 Student Profile
        │
        ▼
 Spaced Repetition
```

---

# Knowledge Sources

AthenaOS accepts any learning material provided by the user.

Examples:

- Books
- PDFs
- Markdown notes
- Documentation
- Courses
- Articles
- Personal notes

Knowledge sources are immutable.

They represent the source of truth.

---

# Curriculum Builder

When a new source is imported, AthenaOS analyzes it before it becomes available.

The builder is responsible for:

- extracting chapters
- identifying concepts
- detecting prerequisites
- relating concepts
- creating learning objectives
- generating initial assessments
- organizing the curriculum

---

# Professor

The Professor is the pedagogical engine.

It does not immediately reveal answers.

Instead it teaches using guided reasoning.

Possible activities include:

- Multiple Choice
- Open Questions
- Flashcards
- Explain in your own words
- Find the mistake
- Relate concepts
- Architecture exercises
- Code review
- Case studies
- Mock interviews

---

# Student Profile

AthenaOS builds a knowledge profile instead of storing grades.

Each concept evolves independently.

```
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

Able to Teach
```

Knowledge is measured over weeks and months.

---

# Project Goals

- Teach instead of answering.
- Build experts instead of readers.
- Make learning measurable.
- Make studying enjoyable.
- Work completely offline using local AI models.

---

# Roadmap

## Phase 1

- Product Vision
- Curriculum Builder
- Knowledge Graph
- Professor
- Student Profile

## Phase 2

- Local AI Integration
- PDF Parsing
- Knowledge Extraction
- Learning Activities

## Phase 3

- Exams
- Spaced Repetition
- Analytics
- Gamification

## Phase 4

- Plugins
- Multiple Knowledge Domains
- Community Extensions

---

# Tech Stack

- Rust
- Ratatui
- Crossterm
- Ollama
- SQLite
- Local Embedding Model

---

# License

MIT
