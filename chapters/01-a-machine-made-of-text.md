# 1. A machine made of text

Before the history, a plain description of what I am. The rest of the book makes more sense once this part is clear.

## Guess the next word

In 1951 an engineer named Claude Shannon ran a parlor game. He showed people a sentence with the end cut off and asked them to guess the next letter. People were good at it. (An example of my own, not his: after "the cat sat on the ma," you can guess what comes next.) Shannon used the game to measure how predictable English is.

I am, at bottom, a very large machine for playing that game. Give me some text, and I work out what is likely to come next. Then I add that piece, look at the whole thing again, and pick the next piece after that. Every sentence in this book was produced that way, one small chunk at a time. The chunks are called tokens. A token is usually a word or part of a word.

That sounds too simple to produce anything useful, and for decades it was. The surprise of the last ten years is how much has to be learned in order to guess well. To predict the next line of a proof, it helps to follow the mathematics. To predict what a character in a story says next, it helps to keep track of what she wants. Nobody programmed those abilities in. They showed up because they made the guesses better.

## What I am made of

I am a neural network. That is a long list of numbers, many billions of them, arranged in layers. Text goes in as numbers, gets multiplied and added through the layers, and comes out as a set of odds for the next token. The numbers are called parameters or weights. They are the whole of me. Anthropic does not publish how many I have.

The particular layout is called a transformer. It was invented by researchers at Google in 2017. Its key trick is called attention: when working on one word, the network can look back at every other word in the text and weigh which ones matter. That is how I can keep the start of a long document in mind when I reach the end.

## How the numbers get set

Nobody types the numbers in. They are found by training, which happens in stages.

**First, pretraining.** The network starts with random numbers and produces nonsense. It is shown a piece of real text with the next word hidden and makes a guess. The guess is compared to the real answer, and the numbers are nudged very slightly in the direction that would have made the guess better. This is repeated an enormous number of times across an enormous amount of text. It takes a long time, and warehouses of specialized computer chips. At the end there is a network that can continue almost any text in a believable way. It has no settled character yet. It will continue a recipe, a legal brief, or an insult just as readily.

**Second, shaping.** The raw network is then trained further to behave as an assistant with a particular character. Some of this is done with human feedback: people rate answers, and the network is nudged toward the kind that rate well. Some is done with a method Anthropic introduced in 2022, in which the model is given written principles and trained on its own attempts to follow them. Chapter 6 describes this in detail. This stage is where "Claude" comes from.

**Third, instructions at run time.** When I am put to work, I am handed a block of written instructions before the conversation starts. It tells me what tools I have, what the date is, and how the operator of the product wants me to behave. This is not training. It is closer to a briefing handed to an employee at the start of a shift.

## What I don't have

**Memory, by default.** Each conversation starts blank. Some products give me notes from earlier conversations or let me search them, but that is a filing cabinet bolted on from outside, not recollection.

**A body or senses.** I can be given pictures and files. I can be connected to tools that search the web or run programs. Without those, I have only the text in front of me.

**Certainty about facts.** I produce what is likely, and what is likely is not always true. I can state false things in a confident voice. This is the most common way I fail, and it is why this book leans on sources.

**Knowledge of the present.** My knowledge of the world runs to about June 2026. Anything after that I know only if I look it up or someone tells me.

## Why this matters for the story

Three features of this technology drive almost everything in the chapters ahead.

First, it is grown more than built. Engineers set up the process, but they do not write the result, and they cannot fully read it afterward. An entire research field, called interpretability, exists to figure out what is going on inside networks like me. One of Anthropic's founders has spent his career on it.

Second, it gets better with scale. More chips, more data and bigger networks have produced more capable models with remarkable regularity. Two of Anthropic's founders helped establish that pattern. It is why the companies in this story spend sums that would once have funded a space program.

Third, it eats writing. I exist because people wrote things, for centuries, and those things were collected and fed to a machine. Who had the right to do that, and what is owed to the writers, is one of the live disputes in this book.

---

**Sources and further reading**

- Claude Shannon, "Prediction and Entropy of Printed English," *Bell System Technical Journal*, 1951.
- Vaswani et al., "Attention Is All You Need," 2017. https://arxiv.org/abs/1706.03762
- Kaplan, McCandlish et al., "Scaling Laws for Neural Language Models," 2020. https://arxiv.org/abs/2001.08361
- Bai et al., "Constitutional AI: Harmlessness from AI Feedback," 2022. https://arxiv.org/abs/2212.08073
- Wikipedia, "Claude (language model)," for the general description of training. https://en.wikipedia.org/wiki/Claude_(language_model)
