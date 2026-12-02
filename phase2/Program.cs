using System.ComponentModel;
using System.Diagnostics;
using System.Globalization;
using System.Text;
using System.Text.Json;

if (args.Length != 2)
{
    Console.Error.WriteLine("Invalid Args! Usage: SpatialBenchmark <spatial-score executable> <scenario.json>");
    return 1;
}

try
{
    var options = new JsonSerializerOptions(JsonSerializerDefaults.Web);
    string scenarioPath = Path.GetFullPath(args[1]);
    var scenario = JsonSerializer.Deserialize<Scenario>(File.ReadAllText(scenarioPath), options)
        ?? throw new InvalidDataException("Missing scenario");
    int cellCount = checked(scenario.Rows * scenario.Columns);
    var occupied = new HashSet<int>();
    if (scenario.Rows <= 0 || scenario.Columns <= 0 || scenario.Pieces.Length > 64
        || scenario.Fixed.Any(placement => placement.Cell < 0 || placement.Cell >= cellCount
        || !occupied.Add(placement.Cell)) || scenario.Pieces.Length > cellCount - occupied.Count)
    {
        throw new InvalidDataException("Invalid dimensions, invalid placements, or more than 64 movable pieces");
    }

    int[] freeCells = Enumerable.Range(0, cellCount).Where(cell => !occupied.Contains(cell)).ToArray();
    using var scorer = new RustScorer(Path.GetFullPath(args[0]), scenarioPath);
    Console.OutputEncoding = Encoding.UTF8;
    Console.WriteLine($"Scenario: {Path.GetFileNameWithoutExtension(scenarioPath)}");
    Console.WriteLine("Starting grid (* fixed, · empty)");
    PrintLayout(scenario, []);

    ShowResult("Greedy", scenario, () => PlacementSearch.Greedy(freeCells, scenario.Pieces, scorer.Score));
    ShowResult("Beam (width 4)", scenario, () => PlacementSearch.Beam(freeCells, scenario.Pieces, scorer.Score, 4));
    const int stochasticBudget = 150;
    const int seed = 42;
    ShowResult($"Random sampling (seed {seed})", scenario,
        () => LayoutSearch.Sample(freeCells, scenario.Pieces.Length, scorer.Score, stochasticBudget, seed));
    ShowResult($"Hill climbing with restarts (seed {seed})", scenario,
        () => LayoutSearch.HillClimb(freeCells, scenario.Pieces, scorer.Score, stochasticBudget, seed));
    ShowResult("Exhaustive", scenario, () => PlacementSearch.Exhaustive(freeCells, scenario.Pieces, scorer.Score));
    return 0;
}
catch (Exception error) when (error is ArgumentException or IOException or InvalidDataException or JsonException
    or InvalidOperationException or OverflowException or Win32Exception)
{
    Console.Error.WriteLine(error.Message);
    return 1;
}

static void ShowResult(string name, Scenario scenario, Func<SearchResult> search)
{
    var warmup = search();
    var timings = new double[5];
    for (int run = 0; run < timings.Length; run++)
    {
        long started = Stopwatch.GetTimestamp();
        search();
        timings[run] = Stopwatch.GetElapsedTime(started).TotalMilliseconds;
    }
    Array.Sort(timings);
    Console.WriteLine();
    Console.WriteLine(string.Create(CultureInfo.InvariantCulture,
        $"{name} | deficit {warmup.Deficit:F3} | {warmup.Evaluations:N0} score calls | {timings[timings.Length / 2]:F3} ms median"));
    if (warmup.BestFoundAt is int bestFoundAt)
    {
        Console.WriteLine($"Best layout first found on call {bestFoundAt}.");
    }
    PrintLayout(scenario, warmup.Cells);
}

static void PrintLayout(Scenario scenario, int[] placements)
{
    var labels = Enumerable.Repeat("·", scenario.Rows * scenario.Columns).ToArray();
    foreach (var fixedPlacement in scenario.Fixed)
    {
        labels[fixedPlacement.Cell] = "*" + fixedPlacement.Entity;
    }
    for (int index = 0; index < placements.Length; index++)
    {
        labels[placements[index]] = scenario.Pieces[index];
    }

    int width = Math.Max(3, labels.Max(label => label.Length));
    string rule = new('─', width + 2);
    var rules = Enumerable.Repeat(rule, scenario.Columns);
    Console.WriteLine("┌" + string.Join("┬", rules) + "┐");
    for (int row = 0; row < scenario.Rows; row++)
    {
        if (row > 0)
        {
            Console.WriteLine("├" + string.Join("┼", rules) + "┤");
        }
        var rowLabels = labels.Skip(row * scenario.Columns).Take(scenario.Columns);
        Console.WriteLine("│" + string.Join("│", rowLabels.Select(label => $" {label.PadRight(width)} ")) + "│");
    }
    Console.WriteLine("└" + string.Join("┴", rules) + "┘");
}

sealed record Scenario(int Rows, int Columns, string[] Pieces)
{
    public FixedPlacement[] Fixed { get; init; } = [];
}

sealed record FixedPlacement(int Cell, string Entity);
