using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace HelloWorld;

internal static class Program
{
    private static ReadOnlySpan<byte> HelloId => "org.example.CosmicNetHello"u8;
    private static ReadOnlySpan<byte> SecondId => "org.example.CosmicNetSecond"u8;
    private static readonly UTF8Encoding Utf8 = new(false, true);

    private static int Main(string[] args)
    {
        try
        {
            if (Native.Version() != Native.AbiVersion)
                throw new InvalidOperationException("Unexpected M0 ABI version");

            switch (args)
            {
                case []:
                    Run(HelloId);
                    break;
                case ["--second"]:
                    Run(SecondId);
                    break;
                case ["--check-abi"]:
                    CheckAbi();
                    break;
                case ["--check-init-failure"]:
                    CheckInitFailure();
                    break;
                default:
                    Console.Error.WriteLine("Usage: HelloWorld [--second | --check-abi | --check-init-failure]");
                    return 2;
            }

            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine(error.Message);
            return 1;
        }
    }

    private static unsafe int Create(ReadOnlySpan<byte> id, nint context, out ulong handle)
    {
        fixed (byte* data = id)
        {
            return Native.Create(data, (nuint)id.Length, &OnEvent, context, out handle);
        }
    }

    private static unsafe int Submit(ulong handle, ReadOnlySpan<byte> label)
    {
        fixed (byte* data = label)
        {
            return Native.SubmitLabel(handle, data, (nuint)label.Length);
        }
    }

    private static void Run(ReadOnlySpan<byte> id)
    {
        var session = new Session();
        var context = GCHandle.Alloc(session);
        ulong handle = 0;
        try
        {
            Expect(Create(id, GCHandle.ToIntPtr(context), out handle), Native.Ok, "create");
            session.Handle = handle;
            Span<byte> initial = stackalloc byte["Olá, COSMIC!"u8.Length];
            "Olá, COSMIC!"u8.CopyTo(initial);
            Expect(Submit(handle, initial), Native.Ok, "initial label");
            initial.Fill((byte)'?');

            var runStatus = Native.Run(handle);
            session.Finish();
            if (session.Error is { } error)
                throw new InvalidOperationException(error);
            Expect(runStatus, Native.Ok, "run");
            if (!session.Ready || !session.Closed)
                throw new InvalidOperationException("The window lifecycle did not complete");
        }
        finally
        {
            if (handle != 0)
                Expect(Native.Destroy(handle), Native.Ok, "destroy");
            context.Free();
        }
    }

    private static void CheckAbi()
    {
        Expect(Create("unknown.id"u8, 0, out var invalidHandle), Native.InvalidArgument, "unknown app ID");
        if (invalidHandle != 0)
            throw new InvalidOperationException("create returned a handle on failure");

        Expect(Create(HelloId, 0, out var handle), Native.Ok, "create");
        try
        {
            Expect(Create(SecondId, 0, out invalidHandle), Native.InvalidState, "second active session");
            if (invalidHandle != 0)
                throw new InvalidOperationException("create returned a handle on failure");

            Expect(Native.Run(handle), Native.InvalidState, "run without initial label");
            Expect(Submit(handle, [0xff]), Native.InvalidArgument, "invalid UTF-8");
            Expect(Submit(handle, []), Native.InvalidArgument, "empty label");
            Expect(Submit(handle, "has\0NUL"u8), Native.InvalidArgument, "embedded NUL");
            Expect(Submit(handle, new byte[16 * 1024 + 1]), Native.InvalidArgument, "oversized label");
            Expect(Submit(handle, "Olá"u8), Native.Ok, "initial label");
            Expect(Submit(handle, "duplicate"u8), Native.InvalidState, "duplicate initial label");
            var workerStatus = Native.Ok;
            var worker = new Thread(() => workerStatus = Native.Run(handle));
            worker.Start();
            worker.Join();
            Expect(workerStatus, Native.InvalidState, "run on worker thread");
            Expect(Native.Stop(handle), Native.InvalidState, "stop before run");
        }
        finally
        {
            Expect(Native.Destroy(handle), Native.Ok, "destroy");
        }

        Expect(Submit(handle, "stale"u8), Native.InvalidState, "submit after destroy");
        Expect(Native.Destroy(handle), Native.InvalidState, "double destroy");
        Expect(Create(SecondId, 0, out var next), Native.Ok, "create after destroy");
        try
        {
            if (handle == 0 || next <= handle)
                throw new InvalidOperationException("Session IDs must increase");
            Expect(Native.Stop(handle), Native.InvalidState, "stop with stale handle");
        }
        finally
        {
            Expect(Native.Destroy(next), Native.Ok, "destroy second session");
        }

        Console.WriteLine("M0 ABI checks passed");
    }

    private static void CheckInitFailure()
    {
        var session = new Session();
        var context = GCHandle.Alloc(session);
        ulong handle = 0;
        try
        {
            Expect(Create(HelloId, GCHandle.ToIntPtr(context), out handle), Native.Ok, "create");
            session.Handle = handle;
            Expect(Submit(handle, "Expected Wayland initialization failure"u8), Native.Ok, "initial label");
            Expect(Native.Run(handle), Native.InternalError, "run without compositor");
            Expect(Native.Run(handle), Native.InvalidState, "retry after failed run");
            Expect(Submit(handle, "stopped"u8), Native.InvalidState, "submit after failed run");
            if (session.Ready || session.Closed || session.Error is not null)
                throw new InvalidOperationException("Unexpected callback during initialization failure");
        }
        finally
        {
            if (handle != 0)
                Expect(Native.Destroy(handle), Native.Ok, "destroy after failed run");
            context.Free();
        }

        Console.WriteLine("M0 initialization failure checks passed");
    }

    private static void Expect(int actual, int expected, string operation)
    {
        if (actual != expected)
            throw new InvalidOperationException($"{operation} returned {actual}; expected {expected}");
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int OnEvent(nint context, byte* data, nuint length)
    {
        Session? session = null;
        try
        {
            session = (Session?)GCHandle.FromIntPtr(context).Target;
            if (session is null || data == null || length is 0 or > 16_385)
                return Native.CallbackError;
            session.OnEvent(new ReadOnlySpan<byte>(data, (int)length));
            return Native.Ok;
        }
        catch (Exception error)
        {
            if (session is not null)
                session.Error = error.Message;
            return Native.CallbackError;
        }
    }

    private sealed class Session
    {
        private readonly int uiThread = Environment.CurrentManagedThreadId;
        internal ulong Handle { get; set; }
        internal Timer? Timer { get; private set; }
        internal bool Ready { get; private set; }
        internal bool Closed { get; private set; }
        internal string? Error;
        private int clicks;
        private bool timerApplied;
        private bool clickApplied;

        internal void Finish()
        {
            Timer?.DisposeAsync().AsTask().GetAwaiter().GetResult();
            if (Ready)
                Console.WriteLine("READY");
            if (timerApplied)
                Console.WriteLine("LABEL Atualizado pelo timer em C#");
            if (clicks > 0)
                Console.WriteLine($"CLICK {clicks}");
            if (clickApplied)
                Console.WriteLine("LABEL Atualizado pelo clique em C#");
            if (Closed)
                Console.WriteLine("CLOSED");
        }

        internal void OnEvent(ReadOnlySpan<byte> data)
        {
            if (Environment.CurrentManagedThreadId != uiThread || Closed)
                throw new InvalidOperationException("Callback thread or lifetime violation");

            switch (data[0])
            {
                case 1 when data.Length == 1 && !Ready:
                    Ready = true;
                    Timer = new Timer(_ =>
                    {
                        var status = Submit(Handle, "Atualizado pelo timer em C#"u8);
                        if (status is not (Native.Ok or Native.InvalidState))
                        {
                            Error = $"Timer submit returned {status}";
                            Native.Stop(Handle);
                        }
                    }, null, TimeSpan.FromSeconds(3), Timeout.InfiniteTimeSpan);
                    break;
                case 2 when data.Length == 1 && Ready:
                    clicks++;
                    Expect(Submit(Handle, "Atualizado pelo clique em C#"u8), Native.Ok, "click label");
                    break;
                case 3 when data.Length > 1:
                    var label = Utf8.GetString(data[1..]);
                    timerApplied |= label == "Atualizado pelo timer em C#";
                    clickApplied |= label == "Atualizado pelo clique em C#";
                    break;
                case 4 when data.Length == 1:
                    Closed = true;
                    break;
                default:
                    throw new InvalidOperationException("Unexpected M0 event");
            }
        }
    }
}