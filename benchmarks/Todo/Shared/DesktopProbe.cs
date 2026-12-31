using System.Text.Json;

namespace TodoWorkload;

// Opt-in benchmark protocol. Normal interactive applications do not start this worker.
public static class DesktopProbe
{
    public static int Count(string[] args)
    {
        var index = Array.IndexOf(args, "--count");
        if (index < 0) return 100;
        if (index + 1 >= args.Length || !int.TryParse(args[index + 1], out var count) || count is < 1 or > 1000)
            throw new ArgumentException("--count requires an integer from 1 to 1000");
        return count;
    }

    public static Task RunAsync(TodoState state, Action toggle, Action refresh,
        Func<Action, Task> dispatch, Action stop) => Task.Run(async () =>
    {
        var sequence = 0;
        while (await Console.In.ReadLineAsync() is { } command)
        {
            if (command == "stop") { stop(); return; }
            await dispatch(() =>
            {
                switch (command)
                {
                    case "toggle": toggle(); break;
                    case "filter":
                        state.Filter = state.Filter == Filter.All ? Filter.Active : Filter.All;
                        refresh(); break;
                    case "snapshot": break;
                    default: throw new ArgumentException($"Unknown benchmark command: {command}");
                }
                Console.WriteLine(JsonSerializer.Serialize(new
                {
                    sequence = ++sequence, command, count = state.Items.Count,
                    completed = state.Items.Count(x => x.Completed), visible = state.Visible.Count()
                }));
            });
        }
        stop();
    });
}
