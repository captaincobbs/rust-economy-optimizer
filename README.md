## What is my project?

For my project I made a split-codebase using C# in Rust. The idea is to simulate a 'game board' where you can place pieces that simulate an economy, then have the program make a recommendation for what action you should take next to improve the economy according to the goals set in the config.

The C# portion reads the grid dimensions and the pieces you want to use, starts the rust scorer, then runs the search algorithms. It sends each candidate layout as JSON, reads the deficits that the Rust program returns, uses that score to decide which layouts to keep or not, then prints each algorithm's best layout, deficit, score calls, and runtime.

The Rust portion entirely handles the simulation, scoring, and serialization. It loads the scenario and economy. For each candidate it applies the placement and adjacency rules, simulation production / consumption for an input number of ticks, then calculates the deficit against the goal resource values. Once it's done it returns the score back to the C# portion.

## What worked / didn't work?

In Rust, the PlacementProblem borrows the scenario data and scoring clones the starting board before placing pieces. The types and cloning make it explicitly clear what gets shared or modifier. C# lets you pass arrays around without being explicit about that. C# makes it easier to share a mutable state, you have to take a lot of precaution to protect against that. In exhaustive search, cloning the best layout because recursion reuses and modifies the same array. Saving the array reference alone would let later steps overwrite the answer.

Rust has the two scoring requests as variants of ScoreRequest, each holding relevant data. The rust compiler can just do pattern matching to handle both, `Option<T>` and `Result<T, E>` are really conveniently handled by rust via the pattern matching. However, the C# try / catch lets me handle benchmark failures more conveniently. A C# method returning double can still throw if Rust exits or sends invalid JSON, and the signature doesn't give the caller any indication of that. Rust makes failure explicit in the return type, whereas C# obviously does not.

The C# searches accept a `Func<int[], double>`, which lets each one call score(layout) without knowing how the score is produced. Rust uses a PlacementSearch enum and match, which makes its supported strategies easy to all see in one place. With the enum design, adding a strategy means updating the hard coded match. With the delegate design, each search is a callable function that the benchmark can run independently. C# just lets me do this a bit more conveniently than Rust.

Working with collections in Rust feels very awkward, it might be a lot more efficient with how they use iterators, but C#'s collection functions are just so much nicer to work with. They have a lot of syntactic sugar baked into the language that lets you extend certain interfaces or make certain operators to support nice syntax features, also the C# LINQ library makes a lot of things very convenient even if it has some performance problems in some cases.

## Which language was better for what?

C# was much nicer for the search algorithms, I could pass the scorer in as a delegate so I could just care about which layout to try next. Rust made me be more explicit about which data I was borrowing or copying and which operations could fail. The exhaustive search is a good example because I wrote it in both languages and had to implement it according to the quirks of each language. If I could redo this project, I would absolutely make the C# side handle serialization and the rust side handle the benchmark tests/calling the C# side. It was a bit awkward interacting with Rust from C#, especially due to the error handling, and also I really dislike Rust's serialization libraries.

Sorry if this makes sense I wrote it with a fever!