using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cosmic.Net.Interop;

public static unsafe partial class Native
{
    private const string Library = "cosmic_dotnet_native";
    public const uint AbiVersion = 1;

    [LibraryImport(Library, EntryPoint = "cosmic_get_abi_version")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    public static partial uint GetAbiVersion();

    [LibraryImport(Library, EntryPoint = "cosmic_create")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    public static partial int Create(byte* appId, nuint length,
        delegate* unmanaged[Cdecl]<nint, byte*, nuint, int> callback, nint context, out ulong handle);

    [LibraryImport(Library, EntryPoint = "cosmic_submit")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    public static partial int Submit(ulong handle, byte* frame, nuint length);

    [LibraryImport(Library, EntryPoint = "cosmic_run")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    public static partial int Run(ulong handle);

    [LibraryImport(Library, EntryPoint = "cosmic_wake")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    public static partial int Wake(ulong handle);

    [LibraryImport(Library, EntryPoint = "cosmic_request_stop")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    public static partial int RequestStop(ulong handle);

    [LibraryImport(Library, EntryPoint = "cosmic_destroy")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    public static partial int Destroy(ulong handle);
}
