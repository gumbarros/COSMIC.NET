using BenchmarkDotNet.Attributes;
using BenchmarkDotNet.Running;

BenchmarkSwitcher.FromAssembly(typeof(Program).Assembly).Run(args);

[MemoryDiagnoser, MedianColumn, MinColumn, MaxColumn]
public class TodoConstruction
{
    [Params(10, 100, 1000)] public int Count { get; set; }
    [Benchmark(Baseline = true)] public object Avalonia() => new TodoAvalonia.TodoView(Count);
    [Benchmark] public object Cosmic() => new TodoCosmic.TodoView(Count);
}

[MemoryDiagnoser, MedianColumn, MinColumn, MaxColumn]
public class TodoUpdates
{
    [Params(10, 100, 1000)] public int Count { get; set; }
    private TodoAvalonia.TodoView avalonia = null!;
    private TodoCosmic.TodoView cosmic = null!;
    [GlobalSetup] public void Setup()
    {
        avalonia = new(Count); cosmic = new(Count);
    }
    [Benchmark(Baseline = true)] public void Avalonia() => avalonia.ToggleAll();
    [Benchmark] public void Cosmic() => cosmic.ToggleAll();
}

[MemoryDiagnoser, MedianColumn, MinColumn, MaxColumn]
public class TodoFiltering
{
    [Params(10, 100, 1000)] public int Count { get; set; }
    private TodoAvalonia.TodoView avalonia = null!;
    private TodoCosmic.TodoView cosmic = null!;
    [GlobalSetup] public void Setup()
    {
        avalonia = new(Count); cosmic = new(Count);
        for (var i = 0; i < Count; i += 2)
        {
            avalonia.State.Items[i].Completed = true;
            cosmic.State.Items[i].Completed = true;
        }
        avalonia.Refresh(); cosmic.Refresh();
    }
    [Benchmark(Baseline = true)] public void Avalonia()
    {
        avalonia.State.Filter = avalonia.State.Filter == TodoWorkload.Filter.All ? TodoWorkload.Filter.Active : TodoWorkload.Filter.All;
        avalonia.Refresh();
    }
    [Benchmark] public void Cosmic()
    {
        cosmic.State.Filter = cosmic.State.Filter == TodoWorkload.Filter.All ? TodoWorkload.Filter.Active : TodoWorkload.Filter.All;
        cosmic.Refresh();
    }
}
