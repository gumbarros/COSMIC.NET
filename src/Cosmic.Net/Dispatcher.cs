namespace Cosmic.Net;

public sealed class Dispatcher
{
    private const int QueueLimit = 1024;
    private const int DrainLimit = 64;
    private readonly Thread owner = Thread.CurrentThread;
    private readonly Lock gate = new();
    private readonly Queue<Work> queue = new();
    private readonly Func<int> wake;
    private bool stopped;

    internal Dispatcher(Func<int> wake)
    {
        this.wake = wake;
    }

    private bool CheckAccess()
    {
        return ReferenceEquals(owner, Thread.CurrentThread);
    }

    public void VerifyAccess()
    {
        if (!CheckAccess())
            throw new InvalidOperationException("The control belongs to the Cosmic.Net UI thread.");
    }

    public void Post(Action action)
    {
        ArgumentNullException.ThrowIfNull(action);
        Enqueue(new Work(action, null, CancellationToken.None));
    }

    public Task InvokeAsync(Action action, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(action);
        if (cancellationToken.IsCancellationRequested)
            return Task.FromCanceled(cancellationToken);
        var completion = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        try
        {
            Enqueue(new Work(action, completion, cancellationToken));
        }
        catch (InvalidOperationException exception)
        {
            completion.TrySetException(exception);
        }

        return completion.Task;
    }

    private void Enqueue(Work work)
    {
        lock (gate)
        {
            if (stopped || queue.Count == QueueLimit)
                throw new InvalidOperationException("Dispatcher is closed or full.");
            queue.Enqueue(work);
            // Native wake is queue-only. The gate keeps a concurrent drain
            // from consuming work until the signal has succeeded.
            if (queue.Count != 1 || wake() == 0)
                return;
            queue.Dequeue();
            throw new InvalidOperationException("Native dispatcher wake failed.");
        }
    }

    internal void Drain()
    {
        VerifyAccess();
        for (var i = 0; i < DrainLimit; i++)
        {
            Work work;
            lock (gate)
            {
                if (!queue.TryDequeue(out work))
                    return;
            }

            work.Run();
        }

        lock (gate)
        {
            if (queue.Count != 0 && wake() != 0)
                throw new InvalidOperationException("Native dispatcher wake failed.");
        }
    }

    internal void Stop()
    {
        lock (gate)
        {
            stopped = true;
            while (queue.TryDequeue(out var work))
                work.Completion?.TrySetCanceled();
        }
    }

    private readonly record struct Work(Action Action, TaskCompletionSource? Completion, CancellationToken Token)
    {
        public void Run()
        {
            if (Token.IsCancellationRequested)
            {
                Completion?.TrySetCanceled(Token);
                return;
            }

            try
            {
                Action();
                Completion?.TrySetResult();
            }
            catch (Exception error) when (Completion is not null)
            {
                Completion.TrySetException(error);
            }
        }
    }

    internal sealed class Context(Dispatcher dispatcher) : SynchronizationContext
    {
        public override void Post(SendOrPostCallback callback, object? state)
        {
            dispatcher.Post(() => callback(state));
        }

        public override void Send(SendOrPostCallback callback, object? state)
        {
            dispatcher.VerifyAccess();
            callback(state);
        }

        public override SynchronizationContext CreateCopy()
        {
            return new Context(dispatcher);
        }
    }
}