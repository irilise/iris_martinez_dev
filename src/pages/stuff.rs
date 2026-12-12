use crate::components::{CardGrid, ExpandableCard};
use leptos::prelude::*;

struct Project {
    title: &'static str,
    tagline: &'static str,
    status: &'static str,
    description: &'static str,
    tags: &'static [&'static str],
}

const PROJECTS: &[Project] = &[
    Project {
        title: "Dilution of Meaning",
        tagline: "Semantic drift in iterative LLM chains",
        status: "Paper in progress",
        description: "What happens to a piece of text when LLMs rephrase it again and again? I'm reproducing Perez et al. (2025), \"When LLMs Play the Telephone Game\",
        running chains of repeated rephrasing over 20 public-domain passages and tracking toxicity, positivity, difficulty, and length. I'm extending it with BERTScore,
        cosine similarity, and calibrated cosine similarity, plus a question-answer chain that models LLM-generated answers propagating across the internet. I treat the chains
        as dynamical systems to look for attractors and to assess risks like bias and model-collapse-like degradation. I'm the sole researcher: the Python pipeline runs the chains
        locally with mlx-lm, starting with Qwen3-0.6B and moving to larger models. Code is at github.com/irilise/dilution_of_meaning.",
        tags: &["AI Research", "LLMs", "Python", "MLX", "BERTScore"],
    },
    Project {
        title: "Measuring Fairness in Text",
        tagline: "Replicating Izzidien et al. (2021) with modern embeddings",
        status: "Paper in progress",
        description: "Measuring abstract qualities of text, like fairness, is useful when studying how language models behave. Izzidien et al. (2021) scored fairness by comparing
        a text's sentence embedding against contrast vectors built from psychological first principles of fairness: responsibility, emotion, public benefit, personal benefit,
        and consequence. Their work used the older Universal Sentence Encoder. I'm replicating their experiments with the Qwen3-Embedding-0.6B model and documenting what changes:
        F1 on their test set, the logistic classifier, correlation with sentiment analysis, and the simplified fair-unfair vector. Early results show a clear improvement, with
        accuracy for the combined vector on their long test set rising from 0.80 to 0.92. Code is at github.com/irilise/fairness_qwen_embedding.",
        tags: &["AI Research", "Fairness", "Embeddings", "Qwen3", "Python", "Replication"],
    },
    Project {
        title: "GPT From Scratch",
        tagline: "Building a language model to understand one",
        status: "Completed",
        description: "I implemented a ~800M-parameter GPT-style transformer language model in PyTorch, following the \"GPT from scratch\" tutorial, and trained it on Wikipedia text.",
        tags: &["PyTorch", "Transformers", "Python", "LLM"],
    },
    Project {
        title: "iris_martinez_dev",
        tagline: "This website",
        status: "Ongoing",
        description: "My personal site, written in Rust with Leptos and styled with Tailwind. Server-side rendered and hydrated in WebAssembly. 
        It's gone through iterations in Vue and React. This Rust version has been super fun, and this time around I've been enjoying making use of AI
        to help me do fancy-but-tedious things like adding pretty animations.",
        tags: &["Rust", "Leptos", "Tailwind", "AI Assisted"],
    },
    Project {
        title: "AIrys",
        tagline: "A personal support AI",
        status: "Ongoing",
        description: "An AI agent I've been dreaming up to support people like me who may struggle with day to day managerial tasks like keeping up with calendars,
        making appointments, and remembering to eat. I envision something like a mini version of the Thunderhead from Neal Shusterman's Arc of a Scythe universe. Ideally,
        I want this system to run on the edge, on consumer hardware.",
        tags: &["Artificial Intelligence", "Python", "HuggingFace", "LLM", "Finetuning", "Agentic AI"],
    },
    Project {
        title: "Laplus Daemon",
        tagline: "Writing about what thrills me",
        status: "Ongoing",
        description: "I'm trying my hand at running a Substack where I tackle writing about the big questions, ideas, and fascinations I have. It's linked on my homepage or you can look it up, @laplusdaemon",
        tags: &["Writing", "Philosophy", "Creative"],
    },
];

/// Renders the "stuff I do" page: a grid of project cards.
#[component]
pub fn Stuff() -> impl IntoView {
    view! {
        <div class="text-zinc-900 dark:text-zinc-100 min-h-screen bg-zinc-100 dark:bg-zinc-900">
            <div class="mx-auto max-w-6xl w-full px-4 py-8">
                <h1 class="text-3xl mb-2">"Stuff I do"</h1>
                <p class="text-xl font-light mb-8">
                    "Projects I'm working on, or have worked on. Tap a card to read more."
                </p>
                <CardGrid>
                    {PROJECTS
                        .iter()
                        .map(|p| {
                            view! {
                                <ExpandableCard
                                    label=p.title
                                    summary=move || {
                                        view! {
                                            <div class="text-sm uppercase tracking-wider text-zinc-500 dark:text-zinc-400">
                                                {p.status}
                                            </div>
                                            <h2 class="text-2xl mt-1">{p.title}</h2>
                                            <p class="text-lg font-light mt-2">{p.tagline}</p>
                                        }
                                    }
                                >
                                    <div class="text-sm uppercase tracking-wider text-zinc-500 dark:text-zinc-400">
                                        {p.status}
                                    </div>
                                    <h2 class="text-4xl mt-1 mb-4">{p.title}</h2>
                                    <p class="text-xl font-light">{p.description}</p>
                                    <ul class="flex flex-wrap gap-2 mt-6">
                                        {p
                                            .tags
                                            .iter()
                                            .map(|t| {
                                                view! {
                                                    <li class="rounded-full bg-teal-600 text-white dark:bg-teal-500 dark:text-zinc-900 px-3 py-1 text-sm">
                                                        {*t}
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                </ExpandableCard>
                            }
                        })
                        .collect_view()}
                </CardGrid>
            </div>
        </div>
    }
}
