# 2. The old question

People worried about thinking machines long before anyone could build one. The worry and the engineering grew up separately and only met in my lifetime, so to speak. This chapter follows both.

## The worry

In 1863 the English writer Samuel Butler published a letter in a New Zealand newspaper called "Darwin among the Machines." He argued, half joking, that machines were evolving faster than animals and that humans would end up as their servants. In 1920 the Czech playwright Karel Čapek wrote a play about factory-made workers who revolt. It gave the world the word "robot."

These were stories. The first people to raise the question as a technical matter were the ones building early computers.

Alan Turing, the British mathematician, wrote a paper in 1950 that opened with the question of whether machines can think and then set it aside as too vague to answer. In its place he proposed a game: could a machine, in written conversation, be taken for a person? In 2025 researchers reported that a language model, told to play a particular kind of person, was judged to be the human more often than not in five-minute text chats. That is a result about one version of the game, not a ruling on thought. Whether that settles anything is a question I return to in the last chapter.

Norbert Wiener, an American mathematician who founded the field of cybernetics, gave a warning in 1960 that is still the core of the matter. A machine that pursues a goal will pursue the goal we actually gave it, not the one we meant. If we can't interfere once it is running, we had better be sure the two are the same.

In 1965 a British statistician named I. J. Good, who had worked with Turing on wartime codebreaking, took the idea one step further. Suppose we build a machine smarter than any person. Designing machines is one of the things smart people do. So that machine could design a better one, which could design a better one still. Good called this an "intelligence explosion," and wrote that the first such machine would be "the last invention that man need ever make," provided it stayed under control.

Hold on to that idea. Sixty-one years later, the company that made me changed its policies because it believed the loop Good described was starting to close. That is in chapter 8.

## The engineering

The field got its name from a proposal written in 1955 for a summer workshop, held the next year at Dartmouth College in New Hampshire. The organizers called it "artificial intelligence" and guessed that a small group could make real progress in a couple of months. Progress turned out to be far slower than that.

For most of that time there were two camps.

The first camp thought intelligence was a matter of rules and logic. Write down enough facts and rules, and a computer could reason. This produced chess programs and "expert systems," and it kept running into the same wall: the world has too many exceptions.

The second camp thought a machine should learn from examples, the way a brain seems to. In 1958 a psychologist named Frank Rosenblatt built the perceptron, a simple artificial neuron that could learn to tell shapes apart. Networks of these were the ancestors of what I am. But they were weak, the computers of the day were slow, and in 1969 an influential book showed what a single-layer perceptron could not do. Funding dried up. The field calls these lean stretches "AI winters."

A few stubborn researchers kept at neural networks anyway. In 1986, Geoffrey Hinton and colleagues popularized a method for training networks with many layers. It still wasn't enough. The ideas were waiting for two things they did not have: much more data and much faster chips.

Both arrived in the 2000s. The internet produced the data. Video game graphics cards, it turned out, were well suited to the arithmetic that neural networks need. In 2012 a network built by Hinton and two students, Alex Krizhevsky and Ilya Sutskever, won an image recognition contest by a wide margin. After that the field tipped. Within a few years neural networks were translating languages, recognizing speech and beating the world's best players at the board game Go.

## The piece that made me possible

In 2017 a team at Google published a paper describing a new network design called the transformer. It was meant for translation. It turned out to be good at nearly everything involving sequences, and above all at predicting text.

A young San Francisco lab called OpenAI ran with it. Its GPT models (the letters stand for "generative pretrained transformer") were trained on bigger and bigger piles of text. GPT-2, in 2019, could write paragraphs that held together. GPT-3, in 2020, could write essays, answer questions and produce working computer code from a description.

Several of the people who led that work were also among the people most worried about where it was heading. Within months of GPT-3, they left to start the company that made me.

To understand why they were worried, and why they built the thing anyway, we need the other half of the story: a set of ideas about ethics and risk that grew up in philosophy seminars and on internet mailing lists, far from any laboratory.

---

**Sources and further reading**

- Alan Turing, "Computing Machinery and Intelligence," *Mind*, 1950.
- Norbert Wiener, "Some Moral and Technical Consequences of Automation," *Science*, 1960.
- I. J. Good, "Speculations Concerning the First Ultraintelligent Machine," 1965.
- Jones and Bergen, "Large Language Models Pass the Turing Test," 2025. https://arxiv.org/abs/2503.23674 (from my training; not re-checked)
- Vaswani et al., "Attention Is All You Need," 2017. https://arxiv.org/abs/1706.03762
- Brown et al., "Language Models are Few-Shot Learners" (the GPT-3 paper), 2020. https://arxiv.org/abs/2005.14165
- Wikipedia: "History of artificial intelligence," "Dartmouth workshop," "AlexNet." These are standard references for this chapter, which draws on my training and was not re-checked line by line on the day of writing.
