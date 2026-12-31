using Cosmic.Net.Controls;

namespace Cosmic.Net;

public sealed class CosmicApp
{
    private static CosmicApp? _current;
    private readonly Session session;

    private CosmicApp(Window window)
    {
        session = new Session(window);
    }

    public static CosmicApp Current => Volatile.Read(ref _current)
                                       ?? throw new InvalidOperationException(
                                           "There is no running Cosmic.Net application.");

    public Dispatcher Dispatcher => session.Dispatcher;

    public void RequestStop()
    {
        session.RequestStop();
    }

    public static void Run(Window window)
    {
        ArgumentNullException.ThrowIfNull(window);
        var app = new CosmicApp(window);
        if (Interlocked.CompareExchange(ref _current, app, null) is not null)
            throw new InvalidOperationException("A Cosmic.Net application is already running.");
        try
        {
            app.session.Run();
        }
        finally
        {
            Volatile.Write(ref _current, null);
        }
    }
}