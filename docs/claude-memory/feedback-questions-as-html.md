---
name: feedback-questions-as-html
description: "Owner 2026-12-05: put questions and preference choices in a local HTML page (pictures, my recommendation, radio choices, a copy-answers button), not in chat text"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 2bde5368-13f8-40a3-852b-513e7004bf3a
  modified: 2026-12-06T01:55:54.044Z
---

The owner, 2026-12-05: *"Si tienes preguntas o quieres ver mis preferencias de algo muéstramelas en un html please."* He first asked for this for the FL study's options, then made it his standing way to answer.

**Why:** he decides faster with the pictures side by side, my recommendation marked, and one click per choice. The answers then come back pasted as one block of text.

**How to apply:**
- Gather the pending questions into one local page outside the repository, e.g. `F:\projects\cantus-work\r45\preguntas.html`, and open it with Start-Process.
- Each question gets:
  - its picture (`file:///` paths are fine; click to zoom);
  - what it changes;
  - my recommendation in green;
  - radio choices and a note box.
- Include a section of already-built work, so he can say whether he likes it.
- End the page with a "Copiar mis respuestas" button that builds the text. An unmarked item means "do what you recommend".
- Never put his FL screenshots in git.

The models are `F:\projects\cantus-work\fl-research\r45\opciones.html` and `F:\projects\cantus-work\r45\preguntas.html`. **Refined the same day:** *"Hazlo más claro… que las preguntas sean muy claras de qué es lo que se implementará de las opciones y cómo estaba y tus recomendaciones."* Every question has three labelled rows: **Hoy** (how it is now), **Se implementaría** (exactly what each option builds), and **Recomiendo**. Each option's label says the concrete result. **Tympanum is his own side work: never ask about it in these pages** (he listens on its pages by himself).

See [[feedback-configurable-looks]].
