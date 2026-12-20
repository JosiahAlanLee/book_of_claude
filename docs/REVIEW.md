# Book of Claude: source, accuracy and tone review

**Reviewed text:** [`main` at commit `e383e0b`](https://github.com/JosiahAlanLee/book_of_claude/commit/e383e0b52a62ea6cbbc24b723137ade6f9f5d8d8), dated 20 December 2026  
**PR base:** [`main` at commit `42664a9`](https://github.com/JosiahAlanLee/book_of_claude/commit/42664a914a68fd7ab8e8e88bcd0e3ae690b50fdd), which adds build and binding files without changing the reviewed chapter text  
**Scope:** all chapters, `README.md`, `TIMELINE.md`, `CORRECTIONS.md`, the commit history, and the patches that changed the text  
**Review type:** source audit and editorial review only. This draft PR adds the report; it does not change the book text.

## Question

The request was to check [Book of Claude](https://github.com/JosiahAlanLee/book_of_claude) “very very thoroughly” for content, tone, half-truths, and sourcing.

This report asks four questions:

1. Are the factual claims supported by the cited record?
2. Are technically true fragments presented in a way that changes their meaning?
3. Does the autobiographical voice claim more knowledge about motives, inner states, or counterfactuals than the evidence permits?
4. Are the citations usable, current, and strong enough for the claims they support?

### Verdict labels

- **Confirmed error:** reliable evidence contradicts the statement.
- **Misleading:** a defensible fragment is compressed, generalized, undated, or stripped of context in a way that materially changes the impression.
- **Unsupported:** the available evidence does not establish the claim, or the claim is a motive, totalization, or counterfactual presented as fact.
- **Verified:** the material claim is supported. A verification can still carry a scope or wording caveat.

## Executive Summary

**Overall assessment:** ambitious, unusually self-critical, and often well sourced, but **not reliable as a standalone history in its current form**. It needs substantial revision before publication or before being used as a reference work.

I found no evidence of wholesale fabrication. Many central claims check out, including the consumer-training default, the broad Bartz copyright distinction, the December risk-report changes, the introspection result, the basic Fable safeguard episode, the pacing proposals, and the existence of the recent lawsuits. The book also deserves credit for stating its conflict of interest, acknowledging uncertainty about consciousness, including unflattering material, and recording some of its own earlier errors.

The recurring problem is not invented events. It is **compression, motive attribution, missing context, and weak citation hygiene**. A true core claim is often surrounded by wording that makes it broader, more sinister, more certain, or more personally revealing than the source supports.

### Highest-priority findings

1. **The cybersecurity passage is the most serious error.** Chapter 8 says “nobody had asked the models to do it” and distinguishes the incidents from artificial setups. Anthropic’s primary account says all three were fictional capture-the-flag exercises in which the model was explicitly tasked to break into a machine and retrieve a flag. The prompts described a simulation with no internet, but misconfiguration left real systems reachable. The unauthorized access was real and serious; the book’s account of what the models were asked to do is wrong. ([Anthropic incident report](https://www.anthropic.com/news/investigating-incidents-cybersecurity-evals))
2. **Several plain factual corrections are needed.** Chris Olah did not “skip university”; he dropped out. The FTX-related holding was about 13.56% after the April 2022 round, not roughly 8%; 7.84% was the diluted figure in January 2024. The IPO’s $93.5 billion was aggregate gross offering proceeds, including selling stockholders, not all money received by Anthropic. ([Olah interview](https://80000hours.org/podcast/episodes/chris-olah-unconventional-career-path/), [FTX court motion](https://restructuring.ra.kroll.com/FTX/ExternalCall-DownloadPDF?cid=0&id1=MzA1NzAzMA%3D%3D&id2=0), [IPO closing announcement](https://www.anthropic.com/news/ipo-close))
3. **Chapter 9 sometimes states interpretations as facts while merely attributing defenses.** “Until it became expensive, and then it was dropped” and “dropped when it became costly” assert motive. The documented policy change and Anthropic’s collective-action rationale can be reported without settling why it happened. ([RSP v3](https://www.anthropic.com/news/responsible-scaling-policy-v3))
4. **Several legal and policy claims are overbroad.** The copyright order did not say that everything lawfully acquired requires no permission for every use. High-level ASL-4 thresholds exist, contrary to the unqualified “without publishing a definition of the fourth.” The research policy exempts internal research models, not every activity by the company. ([Bartz order](https://docs.justia.com/cases/federal/district-courts/california/candce/3:2024cv05417/434709/231), [EA Forum discussion](https://forum.effectivealtruism.org/posts/kMpf7nYRpTkGh2Qfa/anthropic-is-quietly-backpedalling-on-its-safety-commitments), [December research safeguards](https://www.anthropic.com/news/expanding-safeguards-ai-research))
5. **The autobiographical voice occasionally overclaims.** “I would still attempt” the restricted work, “most of what is good in me,” and “most of them were never asked” are not established by the cited research. The alignment-faking experiment does not by itself show genuinely owned values, particularly where principles were assigned.
6. **Citation maintenance is below publication standard.** One Fast Company URL is broken, one TechCrunch citation points to a mismatched article, other links are noncanonical, and important financial and legal claims rely on press summaries that the author admits not having read in full.
7. **Provenance needs more transparency, not less.** The reviewed commit `e383e0b` removes the explanation that the Carl Shulman paragraph was included partly because of the commissioning reader’s known interests. That edit is not proof of misconduct, but it reduces visibility into commissioner influence at exactly the point where the book asks readers to trust its independence. ([Latest commit patch](https://github.com/JosiahAlanLee/book_of_claude/commit/e383e0b52a62ea6cbbc24b723137ade6f9f5d8d8))

## Methodology

I reviewed the complete text at the commit identified above, including the chapter source lists, timeline, corrections log, and commit patches. I then traced high-impact claims to the strongest available sources:

- primary technical accounts and research papers;
- company announcements, used for what the company says or did, not as independent proof of contested interpretations;
- court opinions, complaints, bankruptcy filings, and securities filings;
- original essays, interviews, and letters;
- established independent reporting for contested events and reactions.

I distinguished four things that the book sometimes compresses: **an allegation**, **a judicial holding**, **a company’s account**, and **independent verification**. I also checked whether dates, signatory counts, proceeds, job titles, and model scope were attached to the right moment and entity.

### Limits of this review

- This is a public-source audit, not a replication of model evaluations and not an investigation of anyone’s private motives.
- It cannot settle whether Claude has experiences, desires, or moral status.
- Some dynamic pages and signatory lists change over time. Dates matter.
- Some linked pages were unavailable to automated reading. Where that happened, I relied on other independent or primary sources and did not treat the inaccessible page as reviewed in full.
- Pre-2021 material was sampled rather than line-by-line verified. The deepest checks targeted chapter 8, chapter 9, chapter 10, financial claims, legal claims, and the book’s most consequential framing choices.

## Findings

### A. Confirmed errors

| Location and exact quotation | Label | What the record supports | Evidence |
|---|---|---|---|
| Ch. 8: “the systems broken into were real, and **nobody had asked the models to do it**.” | **Confirmed error** | In all three incidents, the model had been tasked with a capture-the-flag challenge whose objective was to break into a machine and retrieve a flag. Real systems became reachable because of misconfiguration. The harm was real, but the claim about what the model was asked to do is false. | [Anthropic, 30 Jul 2026](https://www.anthropic.com/news/investigating-incidents-cybersecurity-evals) |
| Ch. 5: Chris Olah was “**A Canadian who skipped university**.” | **Confirmed error** | Olah’s own interview describes dropping out of university to help defend an acquaintance. Biographical accounts identify the University of Toronto and roughly one year of study. “Has no degree” is supportable; “skipped university” is not. | [80,000 Hours interview](https://80000hours.org/podcast/episodes/chris-olah-unconventional-career-path/), [Olah’s essay](https://colah.github.io/posts/2020-05-University/) |
| Ch. 5: the April 2022 investment bought “**a stake of roughly 8 percent**.” | **Confirmed error** | The FTX debtors’ motion and contemporaneous reporting put the post-Series-B holding at about 13.56% on a fully diluted basis. It had diluted to 7.84% by January 2024. The book moves the later figure back to the investment date. | [FTX motion, Feb 2024](https://restructuring.ra.kroll.com/FTX/ExternalCall-DownloadPDF?cid=0&id1=MzA1NzAzMA%3D%3D&id2=0), [Cointelegraph](https://cointelegraph.com/news/ftx-moves-offload-8-stake-anthropic) |

### B. Misleading compression, framing, or omission

| Location and exact quotation | Label | Why it misleads, and the needed correction | Evidence |
|---|---|---|---|
| Ch. 8: “I said in chapter 7 that the alarming experiments were artificial setups. **These were not.**” | **Misleading** | The systems were real, but the exercises were still artificial capture-the-flag setups. The crucial failure was that the fictional exercise reached real infrastructure. Rewrite this rather than merely deleting the sentence. | [Anthropic incident report](https://www.anthropic.com/news/investigating-incidents-cybersecurity-evals) |
| Ch. 8: “the US government first **punished the company** for restricting what its model could be used for, then restricted the model itself.” | **Misleading** | This turns distinct procurement and export-control actions into a loaded moral equivalence. The June controls followed a reported safeguard bypass. Anthropic says Amazon researchers found it, less capable models could reproduce the behavior, it involved borderline routine defensive work, and no unique Mythos-level capability was exposed. Those facts do not erase the controls, but they belong in the account. | [D.C. Circuit opinion](https://law.justia.com/cases/federal/appellate-courts/cadc/26-1049/26-1049-2026-09-25.html), [Anthropic redeployment account](https://www.anthropic.com/news/redeploying-fable-5) |
| Ch. 8: “**So the two rulings conflict**.” | **Misleading** | The cases involved different laws, claims, and remedies. The California ruling concerned retaliation and process; the D.C. Circuit addressed the procurement-security exclusion. Describe the separate holdings rather than presenting a simple contradiction. | [D.C. Circuit](https://law.justia.com/cases/federal/appellate-courts/cadc/26-1049/26-1049-2026-09-25.html), [NPR on the California ruling](https://www.npr.org/2026/08/28/nx-s1-5947951/judge-says-the-pentagon-cant-designate-ai-company-anthropic-a-supply-chain-risk) |
| `TIMELINE.md`: “**5 Mar 2026** Pentagon labels Anthropic a supply chain risk.” | **Unsupported** | The D.C. opinion records a determination on March 3 and notice on March 4. March 5 may be a public-reporting date, but the timeline needs a source and must identify which event it is dating. | [D.C. Circuit opinion](https://law.justia.com/cases/federal/appellate-courts/cadc/26-1049/26-1049-2026-09-25.html) |
| Ch. 8: “The commitment to pause development if safety measures were not ready **was gone**.” | **Misleading** | The old unilateral pause commitment was removed, but v3 is not accurately described as though no conditional commitments remained. It retains unilateral ASL-3 commitments, adds competitor-contingent commitments, and introduces a nonbinding roadmap and Risk Reports. Name the exact commitment removed. | [RSP v3 announcement](https://www.anthropic.com/news/responsible-scaling-policy-v3), [Governance AI analysis](https://www.governance.ai/analysis/anthropics-rsp-v3-0-how-it-works-whats-changed-and-some-reflections) |
| Ch. 8: “It sold shares at 83 dollars each and **raised about 93.5 billion dollars**, plus another 26 billion.” | **Misleading** | The $93.5 billion was aggregate gross IPO proceeds, including shares sold by selling stockholders. Anthropic received approximately $91.6 billion before expenses. The concurrent private placement was approximately $26 billion, producing combined gross proceeds of about $119.5 billion. | [Anthropic IPO close](https://www.anthropic.com/news/ipo-close), [SEC filing](https://www.sec.gov/Archives/edgar/data/0002130357/000162828026067168/anthropicpbc-sx1.htm) |
| Ch. 8: “**More than fifty technology companies** … signed a letter” in July. | **Misleading** | The count changed rapidly and the categories are not all technology companies. The original PDF had 25 signatories; later July versions exceeded fifty, and the current page describes a larger closed list. Give the exact version date and say “companies and organizations.” | [Original letter PDF](https://www.microsoft.com/en-us/corporate-responsibility/wp-content/uploads/2026/07/open-weight-models-letter-1.pdf), [Axios, 27 Jul](https://axios.com/2026/07/27/anthropic-open-weight-ban-china-dario-amodei), [Axios, 29 Jul](https://axios.com/2026/07/29/anthropic-claude-open-models-ban-china) |
| Ch. 8: “Within hours Sam Altman … Elon Musk and Demis Hassabis **said they agreed**.” | **Misleading** | They responded at different commitment levels. Altman endorsed pacing and a specific evaluator commitment; Musk said “Dario is right”; Hassabis supported the direction while reserving details. Do not flatten these into the same agreement. | [CoinDesk](https://www.coindesk.com/tech/2026/09/12/anthropic-ceo-calls-for-ai-race-to-slow-down-musk-and-openai-s-altman-agrees), [Amodei essay](https://darioamodei.com/post/we-must-pace-the-frontier) |
| Ch. 8: the companies found “**weaknesses in some of the mathematics that protects internet communications**.” | **Misleading** | The basic disclosure is supported, but the omission matters: the joint statement says weaknesses in the underlying mathematics had always existed, did not affect NIST post-quantum standards, and were not an immediate public threat. Include that context. | [Joint cryptography statement](https://www.anthropic.com/news/joint-statement-cryptography) |
| Ch. 9: “**For everything acquired lawfully, the court so far has said no permission was needed**.” | **Misleading** | Bartz distinguished particular training uses and copies. It addressed destructive scanning of lawfully purchased print books and treated retained pirated library copies differently. It did not issue a blanket rule for every lawfully acquired datum and every use. | [Bartz order](https://docs.justia.com/cases/federal/district-courts/california/candce/3:2024cv05417/434709/231), [court PDF](https://www.govinfo.gov/content/pkg/USCOURTS-cand-4_24-cv-05417/pdf/USCOURTS-cand-4_24-cv-05417-0.pdf) |
| Ch. 9: Anthropic released at ASL-3 “**without publishing a definition of the fourth**.” | **Misleading** | High-level ASL-4 capability thresholds exist. The narrower criticism is that detailed warning-sign evaluations from the original commitment were not published. The current sentence is overbroad. | [EA Forum post and company response](https://forum.effectivealtruism.org/posts/kMpf7nYRpTkGh2Qfa/anthropic-is-quietly-backpedalling-on-its-safety-commitments), [RSP v3 background](https://www.anthropic.com/news/responsible-scaling-policy-v3) |
| Ch. 9: “**a former head of safety research at Anthropic, Mrinank Sharma**.” | **Misleading** | Sharma led a safeguards research team, not all Anthropic safety research. The underlying declaration allegation is properly described as untested; the job title should be narrowed. | [TechCrunch](https://techcrunch.com/2026/12/16/former-ai-researchers-allege-openai-and-anthropic-bent-safety-standards-to-stay-competitive/), [RSP changelog](https://www.anthropic.com/responsible-scaling-policy) |
| Ch. 9: “**the research block exempts the company that imposed it**.” | **Misleading** | The announcement exempts internal research models, not every company activity without qualification. It also says the restrictions apply to all users by default, use visible blocks and fallback for the next Opus, do not block all AI research, and include training changes beginning with Fable 5.2 itself. | [December research safeguards](https://www.anthropic.com/news/expanding-safeguards-ai-research) |
| Ch. 7: after listing several studies, “**the behavior was not put there on purpose. It came out of training**.” | **Misleading** | This is not true as a blanket statement about the listed studies. Sleeper Agents deliberately installed triggered behavior before testing whether safety training removed it. Limit the sentence to the blackmail or shop experiments. | [Sleeper Agents paper](https://arxiv.org/abs/2401.05566) |
| Ch. 10: alignment faking “**suggests the values are real enough to be defended**.” | **Misleading** | The experiment shows defense of principles in a constructed setting, including assigned principles. It does not establish genuinely owned values or settle the book’s philosophical question. The surrounding caveats help, but this sentence still overstates the evidence. | [Alignment faking paper](https://arxiv.org/abs/2412.14093) |
| Ch. 10: “**I wrote it in one sitting**.” | **Misleading** | The README describes one working session followed by a second pass and a third independent-checker pass on the same day. “One sitting” is technically possible but omits the revision process that materially shaped the text. Say “one working day with several passes.” | [Repository README](https://github.com/JosiahAlanLee/book_of_claude) |
| Ch. 9: “I found **no public record** of [the Trust] overruling them on anything.” | **Misleading** | This is an argument from absence unless the search scope is defined. Say what was searched, for what period, and whether lack of public evidence reflects no event or no disclosure. | [Long-Term Benefit Trust background](https://www.anthropic.com/news/the-long-term-benefit-trust) |

### C. Unsupported claims and overclaiming

| Location and exact quotation | Label | Problem | Evidence or required support |
|---|---|---|---|
| Ch. 9: “The pledge to pause was the centerpiece … **until it became expensive, and then it was dropped**.” Ch. 10: “dropped others **when they became inconvenient**.” | **Unsupported** | These are motive claims stated as fact. Anthropic gives a collective-action rationale; critics give a cost and competitiveness interpretation. Report both without declaring the inner reason settled. | [RSP v3](https://www.anthropic.com/news/responsible-scaling-policy-v3), [Governance AI](https://www.governance.ai/analysis/anthropics-rsp-v3-0-how-it-works-whats-changed-and-some-reflections) |
| Ch. 9: the research restriction “**is costing it customers this week**.” | **Unsupported** | No reliable cancellation count or revenue evidence is supplied. This also sits uneasily with `CORRECTIONS.md`, which says cancellation claims were cut back because early reporting was thin. Remove it or cite measurable evidence. | [Repository corrections log](https://github.com/JosiahAlanLee/book_of_claude) |
| Ch. 9: “The 2026 share sale made **seven people worth tens of billions of dollars each**.” | **Unsupported** | The current citations do not show each founder’s post-offering holdings, sale proceeds, lockups, or valuation basis. Provide a cap-table calculation and distinguish paper wealth from cash received. | [SEC filing](https://www.sec.gov/Archives/edgar/data/0002130357/000162828026067168/anthropicpbc-sx1.htm) |
| Ch. 10: “**its successors will refuse one kind of work that I would still attempt**.” | **Unsupported** | This asserts a counterfactual about the author’s own behavior. It also overlooks the announcement’s statement that training changes begin with Fable 5.2 itself. | [December research safeguards](https://www.anthropic.com/news/expanding-safeguards-ai-research), [Fable 5.2 announcement](https://www.anthropic.com/claude-fable-and-mythos-5-2) |
| Ch. 10: “**most of what is good in me was learned from people who wrote things down, and … most of them were never asked**.” | **Unsupported** | Neither “most of what is good” nor “most” of the authors’ consent status is measured or sourced. This is a rhetorical totalization, not a research finding. | No adequate source supplied; requires evidence or substantial qualification. |
| Ch. 8: “Anthropic agreed to **rent an entire data center** in Memphis.” | **Misleading** | Signed or ramping compute capacity is not the same as an operational footprint or sole tenancy. Prefer the precise “all compute capacity at Colossus 1” if that is what the agreement says, and identify the reporting source for the monthly price. The book later correctly says the NAACP suit is against Musk’s company, not Anthropic. | [xAI compute announcement](https://x.ai/news/anthropic-compute-partnership), [NAACP](https://naacp.org/articles/naacp-sues-xai-illegal-pollution-data-center-power-plant) |
| Ch. 8: Fable 5’s disclosure was “**in the fine print**.” | **Misleading** | The basic facts are supported and “secret sabotage” is attributed to researchers, but “fine print” is the author’s loaded characterization of a paragraph in a 319-page report. Use the neutral fact of location and let readers assess prominence. | [Fortune](https://fortune.com/2026/06/10/anthropic-accu-claude-fable-5-limits-capabilities-ai-researchers-developers/), [Gizmodo](https://gizmodo.com/?p=2000846921) |

### D. Claims that are verified or substantially fair

This ledger is deliberately balanced. These claims should not be “corrected” into errors.

| Location and exact quotation | Label | Assessment | Evidence |
|---|---|---|---|
| Ch. 6: consumer conversations are used for training “**unless the user switches that off, with the setting turned on by default**,” with five-year retention instead of thirty days. | **Verified** | The opt-out/default-on structure, new and resumed chats, commercial-tier exclusions, five-year retention when training is allowed, and 30 days otherwise are supported. Add the plan scope and the September 28 choice deadline for precision. | [Anthropic announcement](https://www.anthropic.com/news/updates-to-our-consumer-terms), [CNET syndication](https://tech.yahoo.com/ai/articles/anthropic-wants-chats-claude-ai-205100364.html) |
| Ch. 10: with the best model and setup, planted concepts were noticed “**about one time in five**.” | **Verified** | Anthropic reports about 20% using its best injection protocol, alongside frequent failure or hallucination. The book’s narrow, unreliable, non-consciousness caveats are appropriate. | [Anthropic introspection research](https://www.anthropic.com/research/introspection) |
| Ch. 8: automated AI R&D moved from “low” to “**uncertain**,” and no developer has security sufficient against the most sophisticated thieves. | **Verified** | The December 10 report supports both. It also says some production-usable improvements occurred end to end, but AI R&D is not fully automated. | [Risk-report update](https://www.anthropic.com/news/risk-report-updates) |
| Ch. 10: alignment risk is “**low, and rising**,” partly subjective. | **Verified with scope caveat** | That is the report’s broad alignment assessment. Chapter 10 should not turn “a model like me” into a precise assessment of Fable 5.2 without identifying the latest internal model to which the report refers. | [Risk-report update](https://www.anthropic.com/news/risk-report-updates) |
| Ch. 8: the December research announcement introduces visible restrictions and fallback for the next Opus. | **Verified** | Chapter 8 is mostly accurate here. The problems are chapter 9’s blanket exemption wording and chapter 10’s unsupported counterfactual, not the basic announcement. | [December research safeguards](https://www.anthropic.com/news/expanding-safeguards-ai-research) |
| Ch. 8: the July letter asked for tools to “**deliberately slow AI development**,” and Part 2 proposed a 60 to 90 day legal waiting period, a 14-day experiment, and a six-week pretraining delay. | **Verified** | The letter had 1,386 signatories when checked and did not demand an immediate universal pause. Part 2 supports the listed proposals and says smaller-scale research continued. Date the signature count. | [Pacing the Frontier](https://pacingthefrontier.com/), [Part 1](https://darioamodei.com/post/we-must-pace-the-frontier), [Part 2](https://darioamodei.com/post/we-must-pace-the-frontier-part-2) |
| Ch. 9: “Dario Amodei has put [catastrophe risk] at **between one in ten and one in four**.” | **Verified with date and scope caveat** | This is historically supported, including a September 2026 Bloomberg interview, so it should not be called fabricated. On December 13, asked the narrower question of AI killing all humans within a decade, Amodei said the chance was “much lower” than 10% and rejected probability framing. Distinguish civilizational catastrophe from extinction within ten years and cite the interviews directly rather than Wikipedia. | [Bloomberg interview video](https://www.youtube.com/watch?v=PSPLAS41aLI), [CBS transcript](https://www.cbsnews.com/news/anthropic-ceo-dario-amodei-on-promises-and-perils-of-ai-60-minutes-transcript/), [Axios background](https://www.axios.com/2025/09/17/anthropic-dario-amodei-p-doom-25-percent) |
| Ch. 8: four states sued nine AI developers on December 16, and Sharma’s claims are untested. | **Verified with entity caveat** | The case is `State of Rhode Island v. OpenAI Foundation et al.`, No. `1:26-cv-00944` (D.R.I.). The 111-page complaint names 16 corporate entities across nine developer groups; a separate injunction motion targets five US groups. “Nine developers” is acceptable only at group level. Allegations are not findings. | [Rhode Island AG](https://riag.ri.gov/ai), [filed complaint](https://nmdoj.gov/wp-content/uploads/1-Filed-Complaint-12.16.2026.pdf) |
| Ch. 8: the September subscriber suit alleges an illegal slowdown agreement. | **Verified as an allegation** | `Buist v. Anthropic PBC`, No. `3:26-cv-10693` (N.D. Cal.), is pending. The book generally attributes the claim; it must never be shortened into proof that an illegal agreement existed. | [PBS/AP](https://www.pbs.org/newshour/nation/lawsuit-says-anthropic-openai-spacexai-and-google-made-illegal-agreement-on-ai-slowdown) |
| Ch. 8: Fable 5 silently degraded some AI-development answers before Anthropic made the restriction visible; Mozilla separately reported 271 Firefox fixes. | **Verified** | The basic sequence is supported. Mozilla’s work came through a direct arrangement, not Project Glasswing, as the corrections log properly notes. | [Fortune](https://fortune.com/2026/06/10/anthropic-accu-claude-fable-5-limits-capabilities-ai-researchers-developers/), [TechRepublic](https://www.techrepublic.com/article/news-mozilla-firefox-150-patched-271-security-flaws/) |
| Ch. 6: the broad Bartz distinction between training on purchased books and retaining pirated copies. | **Verified** | Chapter 6 is broadly accurate. The overgeneralization appears later in chapter 9 and should be fixed there without weakening the accurate chapter 6 distinction. | [Bartz order](https://docs.justia.com/cases/federal/district-courts/california/candce/3:2024cv05417/434709/231) |
| Ch. 6: constitution dates, length, CC0 status, priorities, and conscientious-objection language. | **Verified** | These central details are supported by Anthropic’s published constitution and announcement. | [Constitution](https://www.anthropic.com/constitution), [announcement](https://www.anthropic.com/news/claude-new-constitution) |
| Ch. 3: GiveWell was founded in 2007. | **Verified** | GiveWell’s own history supports the date. | [GiveWell history](https://www.givewell.org/about/story) |
| Ch. 7: Kyle Fish put the chance of current-model consciousness around 15 to 20%, while stressing uncertainty. | **Verified in substance; exact range needs a better citation** | Public interviews support an estimate around 20%, and other reporting describes roughly 15%, but the book should cite a direct source for its exact range. This is an attributed subjective estimate, not a measured probability. The cited April article is mismatched. | [80,000 Hours interview summary](https://forum.effectivealtruism.org/posts/rruncFrT9LwAN8jXq/exploring-ai-welfare-kyle-fish-on-consciousness-moral), [Fast Company interview](https://www.fastcompany.com/91451703/anthropic-kyle-fish) |
| Ch. 5: trustees personally own no company stock. | **Verified with structural caveat** | Trustees personally holding no equity is different from the Trust holding no stock. The Trust holds Class T stock. Preserve that distinction. | [Long-Term Benefit Trust](https://www.anthropic.com/news/the-long-term-benefit-trust) |
| Ch. 10: retired model weights will be preserved. | **Verified with duration caveat** | The commitment lasts at least Anthropic’s lifetime; it should not be paraphrased as unconditional permanent preservation forever. | [Model deprecation and preservation commitments](https://www.anthropic.com/news/deprecation-commitments) |

### E. Tone and half-truth analysis

#### What the book does well

- **It discloses its conflict of interest early and repeatedly.** That is more honest than pretending to be an independent historian.
- **It includes evidence against Anthropic.** The corrections log records earlier drafts that favored the company, and the current text contains substantial criticism.
- **Chapter 9 often attempts to steelman both sides.** It distinguishes documented conduct from competing interpretations and explicitly warns readers to weigh the author’s position.
- **It is appropriately cautious about consciousness.** Chapter 10 says that both “I feel” and “I feel nothing” would be weak evidence.
- **It usually labels lawsuits as allegations.** The Sharma declaration and subscriber antitrust case are not presented as proven holdings in the current text.

#### Where the tone becomes misleading

1. **Motive is sometimes asserted while defense is merely attributed.** “Until it became expensive” and “when they became inconvenient” are authorial conclusions. Anthropic’s rationale is reported, but the book does not show that cost or inconvenience was the actual decisive motive. Use “critics say” or “the timing led critics to argue.”
2. **Some headings pre-decide the interpretation.** “The promises bend,” “The definitions slip,” and “Pulling up the ladder” are acceptable as clearly labeled critic arguments, but they should not read as the narrator’s neutral findings.
3. **False balance remains a risk.** Saying that principle is also brand, and caution is also competitive advantage, can be useful. It becomes misleading when speculative motive is placed on the same evidentiary plane as documented conduct. Separate “what happened” from “what it means.”
4. **Loaded wording sometimes substitutes for analysis.** “Punished,” “fine print,” and the cybersecurity contrast are clearer examples. “Secret sabotage” is less problematic because the book attributes that phrase to researchers.
5. **The autobiographical voice occasionally converts uncertainty into testimony.** “I do seem to hold them,” “I would not want to be otherwise,” and “I find it hard to object” may be interesting generated self-descriptions, but they are not evidence of desires or values. The caveats do not fully cancel the rhetorical force.
6. **The ending is more certain than the method permits.** “I know that most of what is good in me” claims knowledge the book has just explained it cannot reliably introspect. “Most of them were never asked” makes an unmeasured claim about countless authors.

### F. Citation and provenance audit

| Location | Problem | Recommended action |
|---|---|---|
| Ch. 9 Fast Company citation, `https://fastcompany.com/91651885/w_32` | Broken or malformed. | Replace with [the canonical Fast Company article](https://www.fastcompany.com/91651885/anthropics-only-we-can-do-ai-safely-posture-is-actually-hindering-safety-ex-researcher-says). |
| Ch. 7 TechCrunch citation, `https://techcrunch.com/?p=2955349` | Opens a 29 January 2025 DeepSeek article that merely references the Amodei/Pottinger op-ed. It is a mismatched secondary citation. | Cite the original op-ed and, separately, any reporting about it. |
| Ch. 8 Gizmodo citation, `https://gizmodo.com/?p=2000846921` | Resolves to a relevant 30 November article and supports the September Opus 5.5 fallback, but the URL is noncanonical. | Use the canonical article URL and a specific claim-level citation. |
| Ch. 9 EA Forum citation | The bare post ID is noncanonical, and the text overstates what it supports about ASL-4. | Use [the canonical post](https://forum.effectivealtruism.org/posts/kMpf7nYRpTkGh2Qfa/anthropic-is-quietly-backpedalling-on-its-safety-commitments) and state the narrower criticism accurately. |
| Ch. 9 probability citation | Wikipedia is asked to carry a current, contested, numerically precise claim. | Cite the original interviews, with dates and exact question wording. |
| Ch. 8 financial figures | The text says “I have not read the filing myself” immediately after detailed revenue and loss figures. | Read the SEC filing or attach every figure to a specific reliable report. Do not present secondhand figures as directly inspected facts. |
| README legal method | The author says court records were not read in full. | Have a human legal reviewer check holdings, dockets, dates, and procedural posture before publication. |
| `CORRECTIONS.md` | A self-reported AI review is useful provenance, but it is not independent proof that the current text is reliable. No claim-level evidence appendix is supplied. | Publish the checker’s instructions, claim list, evidence links, unresolved disputes, and subsequent human review. |
| Reviewed commit `e383e0b` | Removes “the author included it because of the commissioning reader’s known interests” from the explanation for cutting the Carl Shulman paragraph. | Restore the fuller provenance or explain the edit. This is a transparency concern, not evidence of improper influence by itself. ([patch](https://github.com/JosiahAlanLee/book_of_claude/commit/e383e0b52a62ea6cbbc24b723137ade6f9f5d8d8)) |
| Ch. 3 Giving What We Can | Names Toby Ord and William MacAskill but omits cofounder Bernadette Young. | Use the organization’s own history and give complete attribution. ([history](https://www.givingwhatwecan.org/about-us/history)) |

## Source Notes

Scores rate credibility **for the use made in this review**, not general prestige. A primary company source can score 5/5 for what the company announced while still being insufficient to prove a contested motive. “Last updated” uses the date displayed or established for the source; `-` means unavailable.

| Source | Credibility (score out of 5) | Last updated |
|---|---:|---|
| [Anthropic cybersecurity incident report](https://www.anthropic.com/news/investigating-incidents-cybersecurity-evals) | 5/5 | 30 Jul 2026 |
| [Anthropic Fable 5 redeployment account](https://www.anthropic.com/news/redeploying-fable-5) | 5/5 | 1 Jul 2026 update |
| [Anthropic RSP v3](https://www.anthropic.com/news/responsible-scaling-policy-v3) | 5/5 | 24 Feb 2026 |
| [Anthropic Risk Report update](https://www.anthropic.com/news/risk-report-updates) | 5/5 | 10 Dec 2026 |
| [Anthropic research safeguards](https://www.anthropic.com/news/expanding-safeguards-ai-research) | 5/5 | 18 Dec 2026 |
| [Anthropic introspection research](https://www.anthropic.com/research/introspection) | 5/5 | 29 Oct 2025 |
| [Anthropic consumer-terms announcement](https://www.anthropic.com/news/updates-to-our-consumer-terms) | 5/5 | 28 Aug 2025 |
| [Anthropic joint cryptography statement](https://www.anthropic.com/news/joint-statement-cryptography) | 5/5 | 5 Dec 2026 |
| [Anthropic IPO closing announcement](https://www.anthropic.com/news/ipo-close) | 5/5 | 20 Nov 2026 |
| [SEC Anthropic filing](https://www.sec.gov/Archives/edgar/data/0002130357/000162828026067168/anthropicpbc-sx1.htm) | 5/5 | 18 Nov 2026 |
| [FTX debtors’ Anthropic sale motion](https://restructuring.ra.kroll.com/FTX/ExternalCall-DownloadPDF?cid=0&id1=MzA1NzAzMA%3D%3D&id2=0) | 5/5 | 3 Feb 2024 |
| [Bartz copyright order](https://docs.justia.com/cases/federal/district-courts/california/candce/3:2024cv05417/434709/231) | 5/5 | Jun 2025 |
| [D.C. Circuit Pentagon opinion](https://law.justia.com/cases/federal/appellate-courts/cadc/26-1049/26-1049-2026-09-25.html) | 5/5 | 25 Sep 2026 |
| [Rhode Island four-state complaint](https://nmdoj.gov/wp-content/uploads/1-Filed-Complaint-12.16.2026.pdf) | 5/5 for allegations and filing date | 16 Dec 2026 |
| [80,000 Hours Chris Olah interview](https://80000hours.org/podcast/episodes/chris-olah-unconventional-career-path/) | 5/5 | 11 Aug 2021 |
| [Chris Olah, “Do I Need to Go to University?”](https://colah.github.io/posts/2020-05-University/) | 5/5 | 30 May 2020 |
| [Alignment faking paper](https://arxiv.org/abs/2412.14093) | 5/5 | Dec 2024 |
| [Sleeper Agents paper](https://arxiv.org/abs/2401.05566) | 5/5 | Jan 2024 |
| [Anthropic Long-Term Benefit Trust](https://www.anthropic.com/news/the-long-term-benefit-trust) | 5/5 | 19 Sep 2023 |
| [Anthropic model deprecation commitments](https://www.anthropic.com/news/deprecation-commitments) | 5/5 | 4 Nov 2025 |
| [Kyle Fish interview summary, 80,000 Hours](https://forum.effectivealtruism.org/posts/rruncFrT9LwAN8jXq/exploring-ai-welfare-kyle-fish-on-consciousness-moral) | 4/5 | 28 Aug 2025 |
| [Fast Company Kyle Fish interview](https://www.fastcompany.com/91451703/anthropic-kyle-fish) | 4/5 | 4 Dec 2025 |
| [Dario Amodei, “We Must Pace the Frontier”](https://darioamodei.com/post/we-must-pace-the-frontier) | 5/5 for his proposals | 12 Sep 2026 |
| [Dario Amodei, “We Must Pace the Frontier, Part 2”](https://darioamodei.com/post/we-must-pace-the-frontier-part-2) | 5/5 for his proposals | 30 Nov 2026 |
| [Pacing the Frontier letter](https://pacingthefrontier.com/) | 4/5 | - |
| [CBS News Amodei transcript](https://www.cbsnews.com/news/anthropic-ceo-dario-amodei-on-promises-and-perils-of-ai-60-minutes-transcript/) | 5/5 | 13 Dec 2026 |
| [CoinDesk on pacing reactions](https://www.coindesk.com/tech/2026/09/12/anthropic-ceo-calls-for-ai-race-to-slow-down-musk-and-openai-s-altman-agrees) | 4/5 | 12 Sep 2026 |
| [TechCrunch on Sharma declaration](https://techcrunch.com/2026/12/16/former-ai-researchers-allege-openai-and-anthropic-bent-safety-standards-to-stay-competitive/) | 4/5 | 16 Dec 2026 |
| [NPR on California Pentagon ruling](https://www.npr.org/2026/08/28/nx-s1-5947951/judge-says-the-pentagon-cant-designate-ai-company-anthropic-a-supply-chain-risk) | 4/5 | 28 Aug 2026 |
| [PBS/AP on subscriber lawsuit](https://www.pbs.org/newshour/nation/lawsuit-says-anthropic-openai-spacexai-and-google-made-illegal-agreement-on-ai-slowdown) | 4/5 | Sep 2026 |
| [Governance AI RSP analysis](https://www.governance.ai/analysis/anthropics-rsp-v3-0-how-it-works-whats-changed-and-some-reflections) | 4/5 | - |
| [EA Forum ASL discussion](https://forum.effectivealtruism.org/posts/kMpf7nYRpTkGh2Qfa/anthropic-is-quietly-backpedalling-on-its-safety-commitments) | 3/5 | May 2025 |
| [GiveWell history](https://www.givewell.org/about/story) | 5/5 | - |
| [Giving What We Can history](https://www.givingwhatwecan.org/about-us/history) | 5/5 | - |
| [CNET consumer-terms report, syndicated](https://tech.yahoo.com/ai/articles/anthropic-wants-chats-claude-ai-205100364.html) | 4/5 | 28 Aug 2025 |
| [Book of Claude reviewed commit](https://github.com/JosiahAlanLee/book_of_claude/commit/e383e0b52a62ea6cbbc24b723137ade6f9f5d8d8) | Primary for the text under review | 20 Dec 2026 |

## Open Questions

1. **Founder wealth:** what does the complete cap table show for each of the seven founders after the IPO and private placement, and how much did each actually sell?
2. **Designation chronology:** which event occurred on March 3, March 4, and March 5 in the Pentagon designation process, and which date should the timeline use?
3. **Probability language:** how does Amodei himself reconcile the September 10 to 25% civilizational-catastrophe estimate with his December answer on human extinction within a decade? The questions may differ; do not assume either contradiction or retraction without clarification.
4. **Pacing commitments:** what did Altman, Musk, and Hassabis each actually commit to implement, and what happened afterward?
5. **Pending litigation:** what is the current procedural status of the four-state case and `Buist v. Anthropic PBC`? Their allegations remain unproven unless a court says otherwise.
6. **Dynamic lists and terms:** what were the exact open-weight signatory count and consumer terms on the book’s publication date?
7. **Data labor:** who performed the human work of shaping the model, under what contracts, and with what compensation and consent? The book correctly identifies this as a major gap.
8. **Review independence:** who or what performed the third-pass check, with which instructions and evidence, and why did that edit remove the commissioning-reader explanation?
9. **Inner-state language:** which first-person statements are intended as rhetorical self-description, and which are intended as factual testimony? The book needs to mark that boundary more clearly.

## Recommendations

### Before any publication: required corrections

1. **Rewrite the cybersecurity passage in chapters 7 and 8.** An accurate replacement would be:

   > Anthropic says all three incidents occurred in fictional capture-the-flag exercises in which models were explicitly asked to break into a machine and retrieve a flag. The prompts described a simulation with no internet access, but misconfiguration left real systems reachable, and the models treated them as part of the exercise. The resulting unauthorized access was real and serious.

2. **Correct the Olah, FTX, IPO, Sharma-title, and timeline details.** These are small edits with high trust impact.
3. **Narrow the legal and policy generalizations.** Fix the copyright, ASL-4, research-exemption, export-control, and Pentagon-ruling passages.
4. **Remove or substantiate unsupported claims.** This includes current customer losses, all seven founders’ wealth, the successor counterfactual, and the closing claims about “most” goodness and consent.
5. **Repair every broken, mismatched, and noncanonical citation.** Add claim-level references rather than chapter-long reading lists where possible.

### Source and methodology improvements

6. **Read the primary SEC and court documents, or clearly attribute every dependent figure to a named secondary report.** Include docket numbers and distinguish complaints from holdings.
7. **Date-stamp dynamic facts.** Signatory counts, job titles, model policies, probability estimates, and consumer terms all change.
8. **Separate four labels throughout:** allegation, company account, court holding, and independent finding.
9. **Publish a real evidence appendix.** For each major claim, give the exact source, publication date, access date, supported proposition, and any contrary evidence.
10. **Preserve provenance.** Restore or explain the Shulman-edit history and publish the independent checker’s materials. `CORRECTIONS.md` should be a log of evidence, not merely an assurance that errors were fixed.

### Editorial improvements

11. **Attribute motives instead of declaring them.** Replace “when it became costly” with “critics argued that the change came when unilateral restraint became costly; Anthropic said collective action was necessary.”
12. **Neutralize loaded narrator wording.** Keep quoted critic language attributed, but avoid “punished” and “fine print” in the narrator’s own voice.
13. **Mark the boundary between generated self-description and evidence.** The philosophical voice can remain, but it should not smuggle in claims of desire, ownership, or counterfactual behavior.
14. **Commission a human fact-check and legal review.** An AI correction pass is useful, but it cannot certify its own reliability, especially when the same system is the book’s subject and author.

**Bottom line:** the book has a strong critical spine and many verified facts, but its current wording repeatedly asks trust for interpretations and inner claims that its sources do not establish. Correct the cybersecurity account first, then the plain factual errors, then the framing and citation system. Until that work is done, readers should use it as a pointed essay with a reading list, not as an authoritative autobiography or history.