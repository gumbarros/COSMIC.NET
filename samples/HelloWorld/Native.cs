using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace HelloWorld;

internal static unsafe partial class Native
{
    internal const uint AbiVersion = 0x4d30_0001;
    internal const int Ok = 0;
    internal const int InvalidArgument = -1;
    internal const int InvalidState = -3;
    internal const int InternalError = -6;
    internal const int CallbackError = -8;
    private const string Library = "cosmic_dotnet_native";

    [LibraryImport(Library, EntryPoint = "cosmic_m0_version")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint Version();

    [LibraryImport(Library, EntryPoint = "cosmic_m0_create")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int Create(
        byte* id, nuint length, delegate* unmanaged[Cdecl]<nint, byte*, nuint, int> callback,
        nint context, out ulong handle);

    [LibraryImport(Library, EntryPoint = "cosmic_m0_submit_label")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int SubmitLabel(ulong handle, byte* data, nuint length);

    [LibraryImport(Library, EntryPoint = "cosmic_m0_run")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int Run(ulong handle);

    [LibraryImport(Library, EntryPoint = "cosmic_m0_request_stop")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int Stop(ulong handle);

    [LibraryImport(Library, EntryPoint = "cosmic_m0_destroy")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int Destroy(ulong handle);
}