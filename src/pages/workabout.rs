use leptos::prelude::*;
/// Renders the "What I do for money" page.
#[component]
pub fn WorkAbout() -> impl IntoView {
    view! {
        <div class="text-zinc-900 dark:text-zinc-100 min-h-screen bg-zinc-100 dark:bg-zinc-900">
            <div class="mx-auto max-w-6xl w-full px-4">
                <div class="flex flex-col md:flex-row gap-8 md:gap-12 py-8">
                    // Left column — professional summary
                    <div class="flex-1 min-w-0 md:max-w-md">
                        <h1 class="text-3xl mb-4">
                            "What I do for money"
                        </h1>
                        <p class="text-xl font-light text-zinc-900 dark:text-zinc-100">
                            "I'm a computer scientist and recent Rutgers graduate working toward a career in AI/ML research, particularly LLM behavior and AI alignment."
                        </p>
                        <p class="text-xl font-light text-zinc-900 dark:text-zinc-100 mt-4">
                            "I like taking systems apart to understand how and why they work, and I'm looking for opportunities that let me keep learning and exploring the many lovely avenues of knowledge and inquiry."
                        </p>
                    </div>

                    // Right column — the rest of the details
                    <div class="flex-1 min-w-0 md:max-w-xl">
                        // Current research
                        <div class="text-zinc-900 dark:text-zinc-100 mb-10">
                            <h2 class="text-sm font-semibold uppercase tracking-wider text-zinc-500 dark:text-zinc-400 mb-3">
                                "Current research"
                            </h2>
                            <ul class="space-y-4 text-xl font-light">
                                <li>
                                    <div class="text-base text-zinc-500 dark:text-zinc-400">
                                        "Paper in progress"
                                    </div>
                                    <a
                                        class="text-teal-600 dark:text-teal-200 inline-block hover:scale-105 hover:underline"
                                        target="_blank"
                                        href="https://github.com/irilise/dilution_of_meaning"
                                    >
                                        "Dilution of Meaning: Semantic Drift in Iterative LLM Chains"
                                    </a>
                                    <p class="text-base mt-1">
                                        "What happens to a text when LLMs rephrase it over and over? I'm reproducing Perez et al. (2025), \"When LLMs Play the Telephone Game\", and extending it with BERTScore and calibrated cosine similarity, plus a question-answer chain that models LLM-generated answers spreading across the internet. I treat the chains as dynamical systems to find attractors and to assess risks like bias and model-collapse-like degradation."
                                    </p>
                                </li>
                                <li>
                                    <div class="text-base text-zinc-500 dark:text-zinc-400">
                                        "Paper in progress"
                                    </div>
                                    <a
                                        class="text-teal-600 dark:text-teal-200 inline-block hover:scale-105 hover:underline"
                                        target="_blank"
                                        href="https://github.com/irilise/fairness_qwen_embedding"
                                    >
                                        "Measuring fairness in text with modern sentence embeddings"
                                    </a>
                                    <p class="text-base mt-1">
                                        "A replication and extension of Izzidien et al. (2021), \"Measuring a Text's Fairness Dimensions Using Machine Learning Based on Social Psychological Factors\". They score how fair a text is by comparing its embedding against contrast vectors built from psychological first principles of fairness, using the Universal Sentence Encoder. I'm rerunning their experiments with the Qwen3-Embedding-0.6B model instead. Early results show a clear improvement: accuracy for the combined vector on their long test set rose from 0.80 to 0.92."
                                    </p>
                                </li>
                                <li>
                                    <div class="text-base text-zinc-500 dark:text-zinc-400">
                                        "Ongoing"
                                    </div>
                                    <div>"AI alignment self-study"</div>
                                    <p class="text-base mt-1">
                                        "Independent study of AI alignment alongside machine learning and mathematics."
                                    </p>
                                </li>
                            </ul>
                        </div>

                        // Education highlights
                        <div class="text-zinc-900 dark:text-zinc-100">
                            <h2 class="text-sm font-semibold uppercase tracking-wider text-zinc-500 dark:text-zinc-400 mb-3">
                                "Education"
                            </h2>
                            <ul class="space-y-4 text-xl font-light">
                                <li>
                                    <div class="text-base text-zinc-500 dark:text-zinc-400">
                                        "B.S. in Computer Science"
                                    </div>
                                    <div>
                                        "Rutgers University | "
                                        "Graduated May 2026"
                                    </div>
                                    <p class="text-base mt-1">
                                        "Relevant coursework in Machine Learning, Artificial Intelligence, Data Science, Algorithms, Linear Algebra, and Discrete Mathematics."
                                    </p>
                                </li>
                                <li>
                                    <div class="text-base text-zinc-500 dark:text-zinc-400">
                                        "A.S. in Computer Science"
                                    </div>
                                    <div>
                                        "Brookdale Community College | "
                                        "2021 - 2023"
                                    </div>
                                    <p class="text-base mt-1">
                                        "Established a basis in systems programming, algorithms and programming languages."
                                    </p>
                                </li>
                            </ul>
                        </div>

                        // Connect — professional social links
                        <div class="text-zinc-900 dark:text-zinc-100 mt-10">
                            <h2 class="text-sm font-semibold uppercase tracking-wider text-zinc-500 dark:text-zinc-400 mb-3">
                                "Connect"
                            </h2>
                            <ul class="space-y-2 text-xl font-light">
                                <li>
                                    <a
                                        class="text-teal-600 dark:text-teal-200 inline-block hover:scale-105 hover:underline"
                                        href="mailto:irismartinez0129@gmail.com"
                                    >
                                        "irismartinez0129@gmail.com"
                                    </a>
                                </li>
                                <li>
                                    <a
                                        class="text-teal-600 dark:text-teal-200 inline-block hover:scale-105 hover:underline"
                                        target="_blank"
                                        href="https://www.linkedin.com/in/irismartinezdev"
                                    >
                                        "LinkedIn"
                                    </a>
                                </li>
                                <li>
                                    <a
                                        class="text-teal-600 dark:text-teal-200 inline-block hover:scale-105 hover:underline"
                                        target="_blank"
                                        href="https://github.com/irilise"
                                    >
                                        "GitHub"
                                    </a>
                                </li>
                            </ul>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
