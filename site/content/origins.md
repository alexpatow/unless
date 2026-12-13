# Where the ideas come from

Two questions run through the research behind Unless. How do you keep track of the reasons for a conclusion? What can you learn tomorrow that makes a good reason stop counting?

## The red light

John Pollock describes an object that looks red. Then you discover it’s lit by red lights. Your observation was accurate. You’ve lost the basis for inferring the object’s colour. It might still be red. [Defeasible Reasoning, 1987, p. 485](https://www.horty.umiacs.io/courses/readings/pollock-1987-defreasoning.pdf#page=5)

Imagine adapting that example for a museum catalogue. A stage photograph shows a singer in a red coat with brass buttons. A lighting plan turns up. The entire stage was lit red.

Keep the photograph. It still tells you something about the buttons. Remove the inference about the coat’s colour. If a wardrobe ledger independently records a red coat, the caption can stay. The editor can still see that one of its sources fell away.

That’s the purpose of an **undercut**. It gives you a way to challenge one use of a source without losing every observation it supports.

## The second witness

In Sanjay Modgil and Henry Prakken’s example, you see John in London. Jan places him in Amsterdam around the same time. You then learn that Jan has a reason to provide an alibi. [The ASPIC+ framework for structured argumentation, 2014, §2](https://webspace.science.uu.nl/~prakk101/pubs/ASPICtutorial.pdf#page=3)

There are two distinct changes. The first introduces a reason against your conclusion. The second calls that opposing reason into question. If a reviewer accepts the objection, your original observation can carry the conclusion again. Nobody had to go back to London for a second sighting.

In Unless, the reviewer decides how to treat the witness. The engine tracks which arguments that decision changes. A possible motive alone has no automatic effect.

## Why keep a graph?

Jon Doyle’s [A Truth Maintenance System, 1979](https://dspace.mit.edu/entities/publication/5377b306-4ecc-4687-b1f5-78cbb4a0543a) records justifications so a program can revise its beliefs and explain its actions. Johan de Kleer’s [An Assumption-Based TMS, 1986](https://dekleer.org/Publications/An%20Assumption-Based%20TMS.pdf) tracks sets of assumptions under which a conclusion follows.

For an application, the practical question is whether two apparently independent reasons can fail together. Trace both studies back to their data. If they share a sample, one correction might affect both. [Try the shared sample example](/docs/what-if/).

Unless borrows these questions. Its [evaluation rules](/docs/technical-specs/) describe precisely how the Rust engine answers them.
