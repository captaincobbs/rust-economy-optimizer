sealed record FillResult(string[] Entities, double Deficit, int Evaluations);

static class LayoutSearch
{
    public static FillResult Fill(int cellCount, string[] pieces, Func<string[], double> score, int budget, int seed)
    {
        var choices = pieces.Distinct(StringComparer.Ordinal).ToArray();
        if (cellCount > 0 && choices.Length == 0)
        {
            throw new InvalidOperationException("Fill requires at least one entity type in pieces");
        }

        var random = new Random(seed);
        string[] current = RandomFill();
        double currentDeficit = score(current);
        string[] best = current;
        double bestDeficit = currentDeficit;
        int evaluations = 1;
        int attemptsWithoutImprovement = 0;
        while (evaluations < budget && bestDeficit > 0 && cellCount > 0 && choices.Length > 1)
        {
            bool restart = attemptsWithoutImprovement >= Math.Max(32, cellCount);
            string[] candidate = restart ? RandomFill() : (string[])current.Clone();
            if (restart)
            {
                attemptsWithoutImprovement = 0;
            }
            else
            {
                int cell = random.Next(cellCount);
                int other = random.Next(cellCount);
                if (random.Next(2) == 0 && candidate[cell] != candidate[other])
                {
                    (candidate[cell], candidate[other]) = (candidate[other], candidate[cell]);
                }
                else
                {
                    int choice = random.Next(choices.Length - 1);
                    if (choice >= Array.IndexOf(choices, candidate[cell]))
                    {
                        choice++;
                    }
                    candidate[cell] = choices[choice];
                }
            }

            double candidateDeficit = score(candidate);
            evaluations++;
            attemptsWithoutImprovement = candidateDeficit < currentDeficit ? 0 : attemptsWithoutImprovement + 1;
            if (restart || candidateDeficit <= currentDeficit)
            {
                current = candidate;
                currentDeficit = candidateDeficit;
            }
            if (candidateDeficit < bestDeficit)
            {
                best = candidate;
                bestDeficit = candidateDeficit;
            }
        }

        return new FillResult(best, bestDeficit, evaluations);

        string[] RandomFill() =>
            Enumerable.Range(0, cellCount).Select(_ => choices[random.Next(choices.Length)]).ToArray();
    }

    public static SearchResult Sample(int[] freeCells, int pieceCount, Func<int[], double> score, int budget, int seed)
    {
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(budget);
        var random = new Random(seed);
        int[] best = [];
        double bestDeficit = double.PositiveInfinity;
        int bestFoundAt = 0;
        for (int evaluation = 0; evaluation < budget; evaluation++)
        {
            int[] positions = RandomLayout(freeCells, pieceCount, random);
            double deficit = score(positions);
            if (evaluation == 0 || deficit < bestDeficit)
            {
                best = positions;
                bestDeficit = deficit;
                bestFoundAt = evaluation + 1;
            }
        }

        return new SearchResult(best, bestDeficit, budget, bestFoundAt);
    }

    public static SearchResult HillClimb(int[] freeCells, string[] pieces, Func<int[], double> score, int budget, int seed)
    {
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(budget);
        var random = new Random(seed);
        int evaluations = 0;
        int[] best = [];
        double bestDeficit = double.PositiveInfinity;
        int bestFoundAt = 0;
        while (evaluations < budget)
        {
            int[] current = RandomLayout(freeCells, pieces.Length, random);
            double currentDeficit = Evaluate(current);
            while (evaluations < budget)
            {
                int[] next = current;
                double nextDeficit = currentDeficit;
                foreach (int[] candidate in Neighbors(current, freeCells, pieces).Take(budget - evaluations))
                {
                    double deficit = Evaluate(candidate);
                    if (deficit < nextDeficit)
                    {
                        next = candidate;
                        nextDeficit = deficit;
                    }
                }

                if (ReferenceEquals(next, current))
                {
                    break;
                }

                current = next;
                currentDeficit = nextDeficit;
            }
        }

        return new SearchResult(best, bestDeficit, evaluations, bestFoundAt);

        double Evaluate(int[] positions)
        {
            double deficit = score(positions);
            if (evaluations == 0 || deficit < bestDeficit)
            {
                best = positions;
                bestDeficit = deficit;
                bestFoundAt = evaluations + 1;
            }

            evaluations++;
            return deficit;
        }
    }

    private static int[] RandomLayout(int[] freeCells, int pieceCount, Random random)
    {
        var shuffled = (int[])freeCells.Clone();
        for (int index = 0; index < pieceCount; index++)
        {
            int selected = random.Next(index, shuffled.Length);
            (shuffled[index], shuffled[selected]) = (shuffled[selected], shuffled[index]);
        }

        return shuffled[..pieceCount];
    }

    private static IEnumerable<int[]> Neighbors(int[] positions, int[] freeCells, string[] pieces)
    {
        int[] empty = freeCells.Except(positions).ToArray();
        for (int index = 0; index < positions.Length; index++)
        {
            foreach (int cell in empty)
            {
                var moved = (int[])positions.Clone();
                moved[index] = cell;
                yield return moved;
            }

            for (int other = index + 1; other < positions.Length; other++)
            {
                if (pieces[index] == pieces[other])
                {
                    continue;
                }

                var swapped = (int[])positions.Clone();
                (swapped[index], swapped[other]) = (swapped[other], swapped[index]);
                yield return swapped;
            }
        }
    }
}
