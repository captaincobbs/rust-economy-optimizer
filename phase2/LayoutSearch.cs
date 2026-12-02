static class LayoutSearch
{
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
