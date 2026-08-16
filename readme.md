# AthenaOS

> Transform any collection of documents into a personal professor.

AthenaOS is an open-source learning operating system designed to help people achieve **true mastery** of any domain through active learning, continuous evaluation and spaced repetition.

Instead of passively reading books, AthenaOS builds a personalized curriculum from your own knowledge sources and guides you through lessons, exams and practical activities until concepts become long-term knowledge.

## Philosophy

Most AI assistants answer questions.

AthenaOS teaches.

The goal is not to finish a book.

The goal is to understand it deeply enough to explain it, apply it and remember it months later.

Knowledge is earned through practice.

## Core Principles

### Knowledge First

Every answer must originate from user-provided knowledge sources.

AthenaOS never invents information.

### Active Learning

Students learn by solving problems.

Instead of summarizing documents, AthenaOS continuously challenges the learner through different learning activities.

### Long-Term Mastery

Passing an exam is not enough.

AthenaOS measures whether knowledge survives over time.

### Adaptive Teaching

Every student learns differently.

AthenaOS continuously adjusts the learning plan according to performance.

### Explainability

Every correction must be traceable back to the original knowledge source.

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

# Project Goals

- Teach instead of answering.
- Build experts instead of readers.
- Make learning measurable.
- Make studying enjoyable.
- Work completely offline using local AI models.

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

# Code Architecture & SOLID Principles

AthenaOS sigue una estructura modular aplicando los principios **SOLID** para garantizar la mantenibilidad, escalabilidad y separación de responsabilidades:

### Estructura de Módulos (`AthenaOS/src/`)

- **`book.rs` (Modelo de Dominio)**: Contiene la definición de datos base (`Book`). Cumple con la responsabilidad única (SRP) al centrarse solo en la representación del dominio.
- **`scanner.rs` (Servicio de Lectura y Escaneo)**: Encargado de la localización, escaneo y filtrado de archivos compatibles en el sistema de archivos, aislando la lógica I/O.
- **`ui.rs` (Capa de Presentación)**: Gestiona la interfaz en consola (TUI) mediante `ratatui` y `crossterm`, separando completamente la visualización de la lógica del sistema.
- **`utils.rs` (Utilidades)**: Funciones auxiliares puras (formateo de tamaños, tipos de archivos) libres de efectos secundarios.
- **`main.rs` (Punto de Entrada / Orquestador)**: Actúa únicamente como coordinador inicial, delegando las tareas en los módulos correspondientes.

# Tech Stack

- Rust
- Ratatui
- Crossterm
- Ollama
- SQLite
- Local Embedding Model

# Specs

- [SPEC-000](specs/SPEC-00-product-vision.md) — Visión del producto y objetivos principales de AthenaOS.
- [SPEC-001](specs/SPEC-01-knowledge-foundations.md) — Define el dominio del conocimiento y las entidades principales de AthenaOS.
- [SPEC-002](specs/SPEC-02-knowledge-import-pipeline.md) — Especifica el pipeline de importación desde un documento hasta conocimiento estructurado.
- [SPEC-003](specs/SPEC-003-knowledge-graph.md) — Modela el Knowledge Graph y las relaciones entre conceptos.
- [SPEC-004](specs/SPEC-004-professor-class-builder.md) — Define cómo el Professor decide qué enseñar y cómo construir una clase personalizada.
- [SPEC-005](specs/SPEC-005-lesson-structure-lifecycle.md) — Describe la estructura, composición y ciclo de vida de una Lesson.
- [SPEC-006](specs/SPEC-006-learning-activities-generation.md) — Define cómo se generan preguntas y actividades de aprendizaje dinámicamente.
- [SPEC-007](specs/SPEC-007-student-profile-progress.md) — Modela el perfil del estudiante y el seguimiento de su progreso.
- [SPEC-008](specs/SPEC-008-concept-mastery-evolution.md) — Especifica el cálculo y evolución del porcentaje de dominio de cada concepto.
- [SPEC-009](specs/SPEC-009-spaced-repetition-algorithm.md) — Define el algoritmo de repetición espaciada y planificación de repasos.
- [SPEC-010](specs/SPEC-010-ai-models-integration.md) — Abstrae la integración con modelos de IA y distintos proveedores.
- [SPEC-011](specs/SPEC-011-prompt-architecture.md) — Estandariza la arquitectura de prompts utilizados por AthenaOS.
- [SPEC-012](specs/SPEC-012-concept-evidence-traceability.md) — Gestiona las evidencias que respaldan cada concepto y garantizan la trazabilidad.
- [SPEC-013](specs/SPEC-013-personalized-curriculum-builder.md) — Define cómo se construye un currículo personalizado a partir del Knowledge Graph.
- [SPEC-014](specs/SPEC-014-database-schema-persistence.md) — Especifica el esquema de base de datos y la estrategia de persistencia.
- [SPEC-015](specs/SPEC-015-workspace-file-structure.md) — Describe la organización del workspace y la estructura de archivos del proyecto.
- [SPEC-016](specs/SPEC-016-tui-user-experience.md) — Define la experiencia de usuario y las pantallas de la interfaz TUI.
- [SPEC-017](specs/SPEC-017-system-configuration.md) — Centraliza la configuración del sistema y sus opciones personalizables.
- [SPEC-018](specs/SPEC-018-plugin-extension-architecture.md) — Diseña la arquitectura de extensiones y el sistema de plugins.

# License

MIT
