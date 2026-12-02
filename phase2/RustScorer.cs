using System.Diagnostics;
using System.Text.Json;

sealed class RustScorer : IDisposable
{
    private readonly Process process;

    public RustScorer(string executable, string scenario)
    {
        var options = new ProcessStartInfo(executable)
        {
            UseShellExecute = false,
            RedirectStandardInput = true,
            RedirectStandardOutput = true
        };
        options.ArgumentList.Add(scenario);
        process = Process.Start(options) ?? throw new InvalidOperationException("Could not start the Rust scorer");
    }

    public double Score(int[] cells) => ScoreRequest(cells);

    public double ScoreFill(string[] entities) => ScoreRequest(new { entities });

    private double ScoreRequest<T>(T request)
    {
        process.StandardInput.WriteLine(JsonSerializer.Serialize(request));
        process.StandardInput.Flush();
        string response = process.StandardOutput.ReadLine()
            ?? throw new IOException("The Rust scorer exited without responding");

        using var document = JsonDocument.Parse(response);
        if (document.RootElement.TryGetProperty("error", out var error))
        {
            throw new InvalidOperationException($"Rust scorer: {error.GetString()}");
        }

        return document.RootElement.GetProperty("deficit").GetDouble();
    }

    public void Dispose()
    {
        using (process)
        {
            process.StandardInput.Close();
            if (!process.WaitForExit(2000))
            {
                process.Kill();
                process.WaitForExit();
            }
        }
    }
}
