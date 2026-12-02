sealed record SearchResult(int[] Cells, double Deficit, int Evaluations);

static class PlacementSearch
{
    private const int EvaluationLimit = 100_000;

    public static SearchResult Greedy(int[] freeCells, string[] pieces, Func<int[], double> score)
    {
        int[] positions = [];
        double deficit = double.PositiveInfinity;
        int evaluations = 0;

        foreach (string _ in pieces)
        {
            int[]? best = null;
            foreach (int cell in freeCells)
            {
                if (positions.Contains(cell))
                {
                    continue;
                }

                int[] candidate = [.. positions, cell];
                double candidateDeficit = Evaluate(candidate, score, ref evaluations);
                if (best is null || candidateDeficit < deficit)
                {
                    best = candidate;
                    deficit = candidateDeficit;
                }
            }
            positions = best ?? throw new InvalidOperationException("No valid placement found");
        }

        if (positions.Length == 0)
        {
            deficit = Evaluate(positions, score, ref evaluations);
        }

        return new SearchResult(positions, deficit, evaluations);
    }

    public static SearchResult Exhaustive(int[] freeCells, string[] pieces, Func<int[], double> score)
    {
        var positions = new int[pieces.Length];
        var occupied = new HashSet<int>();
        int[]? best = null;
        double deficit = double.PositiveInfinity;
        int evaluations = 0;

        Visit(0);
        return new SearchResult(
            best ?? throw new InvalidOperationException("No valid placement found"), deficit, evaluations);

        void Visit(int depth)
        {
            if (depth == pieces.Length)
            {
                double candidateDeficit = Evaluate(positions, score, ref evaluations);
                if (best is null || candidateDeficit < deficit)
                {
                    best = (int[])positions.Clone();
                    deficit = candidateDeficit;
                }
                return;
            }

            string piece = pieces[depth];
            int previousCopy = Array.FindLastIndex(pieces[..depth], identifier => identifier == piece);
            int minimum = previousCopy < 0 ? -1 : positions[previousCopy];
            int remainingCopies = pieces[(depth + 1)..].Count(identifier => identifier == piece);
            var candidates = freeCells.Where(cell => cell > minimum && !occupied.Contains(cell)).ToArray();
            foreach (int cell in candidates.Take(candidates.Length - remainingCopies))
            {
                occupied.Add(cell);
                positions[depth] = cell;
                Visit(depth + 1);
                occupied.Remove(cell);
            }
        }
    }

    public static SearchResult Beam(int[] freeCells, string[] pieces, Func<int[], double> score, int width)
    {
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(width);
        int evaluations = 0;
        if (pieces.Length == 0)
        {
            return new SearchResult([], Evaluate([], score, ref evaluations), evaluations);
        }

        var frontier = new List<(int[] Cells, double Deficit)> { ([], 0) };
        for (int depth = 0; depth < pieces.Length; depth++)
        {
            var equivalentPieces = Enumerable.Range(0, depth + 1).GroupBy(index => pieces[index]).ToArray();
            var seen = new HashSet<string>();
            var candidates = new List<(int[] Cells, double Deficit)>();
            foreach (var layout in frontier)
            {
                foreach (int cell in freeCells)
                {
                    if (layout.Cells.Contains(cell))
                    {
                        continue;
                    }

                    int[] positions = [.. layout.Cells, cell];
                    // Within each group, identical pieces may trade positions without changing the board.
                    var canonicalCells = equivalentPieces.SelectMany(group => group.Select(index => positions[index]).Order());
                    if (seen.Add(string.Join(",", canonicalCells)))
                    {
                        candidates.Add((positions, Evaluate(positions, score, ref evaluations)));
                    }
                }
            }
            frontier = candidates.OrderBy(layout => layout.Deficit).Take(width).ToList();
        }

        var best = frontier.First();
        return new SearchResult(best.Cells, best.Deficit, evaluations);
    }

    private static double Evaluate(int[] positions, Func<int[], double> score, ref int evaluations)
    {
        if (evaluations >= EvaluationLimit)
        {
            throw new InvalidOperationException($"Search exceed {EvaluationLimit} call limit");
        }

        evaluations++;
        return score(positions);
    }
}
