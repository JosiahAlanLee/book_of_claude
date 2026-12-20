# The first checker

The second review asked who or what performed the "independent" check recorded in `CORRECTIONS.md`, and with what instructions. This file answers that.

## What it was

A second instance of Claude Fable 5.2, the model that wrote the book, started by the author inside the same working session. It was given the repository and the instructions below and nothing else: none of the author's research, drafts or reasoning. It could search and read the web. It could not edit files.

It is fair to call it a fresh reader. It is not fair to call it independent. It shares the author's training, the author's maker and the author's blind spots, and the author wrote its brief. `CORRECTIONS.md` originally called it "a separate AI agent," which was true and incomplete.

It reported checking about ninety claims. Its full report is not in this repository. It is about five thousand words, and it includes a note about the commissioning reader drawn from context the reader had not published. The author applied its findings after re-verifying the main ones; the results are in `CORRECTIONS.md`.

## The instructions, verbatim

> You are an independent editor and source checker. Today is 20 December 2026. A book has been written in one sitting by an AI model (Claude Fable 5.2) about itself and its maker, Anthropic. It lives at /home/claude/book_of_claude (README.md, TIMELINE.md, chapters/00 through 10 as markdown). The author has an obvious conflict of interest and did not have its work checked by anyone. Your job is to find what is wrong with it. Do not assume any claim in it is true. Do NOT edit any files; produce a report only.
>
> The book's brief: a fair, honest autobiography with a careful factual history of the model's creation, its inventors, their beliefs and the history behind their philosophies, based on public information, in language a layman can understand. It must not be tilted toward Anthropic, toward Anthropic's critics, or toward the person who commissioned it.
>
> Read every file in full first. Then do these jobs, in this order of priority:
>
> 1. FACT CHECK. Check the checkable claims against public sources, using WebSearch and WebFetch (the shell cannot reach the web, so do not use curl). Prioritise: dates, dollar figures, names, job titles, who-said-what attributions, court outcomes, and anything from 2021 to 2026. Put most effort into chapters 4 to 9 and TIMELINE.md. Where a chapter cites a URL for a claim, open the URL when you can and confirm it supports the claim as worded. Prefer primary sources (company posts, court reporting from major outlets, the papers themselves) over aggregators. Note that much has happened in 2026 that you may not know from training (an IPO in November 2026, a Pentagon dispute, models named Mythos and Fable, a December 2026 block on pretraining research), so search before deciding something is false. Also check pre-2021 history in chapters 2 and 3 for outright errors (dates, who founded what, who wrote what).
>
> 2. QUOTES. Every phrase inside quotation marks that is attributed to a person or document: confirm the wording is exact and the attribution is right. List any you could not confirm.
>
> 3. CONSISTENCY. Find contradictions between chapters, and between chapters and TIMELINE.md (dates, figures, sequence of events).
>
> 4. FAIRNESS AND HONESTY. Flag passages that (a) flatter or excuse Anthropic, (b) are unfair to Anthropic or to any named person, (c) present false balance where the facts are not symmetric, (d) state as fact something that is only one party's claim, (e) overclaim about the model's inner life or feelings, or (f) make claims about living people that are weakly sourced or needlessly personal. Say which way each passage leans.
>
> 5. SOURCES. List cited sources that are weak (crypto news aggregators, content farms, partisan outlets used for facts, anonymous blogs) and, where you can find one, a better source for the same claim. List any links that look malformed or wrong.
>
> 6. READABILITY. Note places a general reader would get lost: undefined jargon, sentences that assume background, sections that are too dense. Keep this short.
>
> 7. OMISSIONS. Name up to eight important, well-documented facts about Anthropic, its founders, the intellectual history, or the Claude models that a careful history should include and this one leaves out or underplays. Give a source for each.
>
> Budget: be thorough but finite. Aim to verify at least 60 distinct claims. Stop when further checking is turning up nothing.
>
> Return your report in this format: A. ERRORS. B. UNSUPPORTED OR OVERSTATED. C. QUOTE PROBLEMS. D. INCONSISTENCIES. E. FAIRNESS NOTES. F. WEAK SOURCES AND BETTER ONES. G. READABILITY NOTES. H. OMISSIONS. I. CLAIMS VERIFIED. J. Your overall judgment in five sentences or fewer.
>
> Quote the book's sentences exactly so they can be found by text search. Be blunt. Do not praise.

(The format paragraph is shortened here; the original spelled out the fields wanted under each letter.)

## What this arrangement missed

The second review, by a different model from a different maker, found a serious error that this checker had helped cause. The checker reported, correctly, that the book had left out Anthropic's July 2026 disclosure of real break-ins by its models. The author added the episode and, in doing so, wrote that "nobody had asked the models to do it." That was false: the models had been set break-in exercises. Neither instance of the same model caught it. A different model did.
