namespace Cosmic.Net.Protocol;

public readonly record struct DrawingPoint(float X, float Y);

public readonly record struct DrawingColor(byte Red, byte Green, byte Blue, byte Alpha = 255);

public union DrawingShape(DrawingRectangle, DrawingCircle, DrawingLine) : IEquatable<DrawingShape>
{
    public bool Equals(DrawingShape other)
    {
        return Equals(Value, other.Value);
    }

    public override bool Equals(object? obj)
    {
        return obj is DrawingShape other && Equals(other);
    }

    public override int GetHashCode()
    {
        return Value?.GetHashCode() ?? 0;
    }
}

public sealed record DrawingRectangle(DrawingPoint Position, float Width, float Height, DrawingColor Color);

public sealed record DrawingCircle(DrawingPoint Center, float Radius, DrawingColor Color);

public sealed record DrawingLine(DrawingPoint Start, DrawingPoint End, float StrokeWidth, DrawingColor Color);

public sealed record DrawingValue
{
    public const int MaxShapes = 256;

    public DrawingValue(IEnumerable<DrawingShape> shapes)
    {
        ArgumentNullException.ThrowIfNull(shapes);
        var copy = new List<DrawingShape>();
        foreach (var shape in shapes)
        {
            if (copy.Count == MaxShapes)
                throw new ProtocolException("Drawing exceeds 256 shapes.");
            if (!ValidShape(shape))
                throw new ProtocolException("Drawing shape has invalid dimensions or coordinates.");
            copy.Add(shape);
        }

        Shapes = copy.AsReadOnly();
    }

    public IReadOnlyList<DrawingShape> Shapes { get; }

    public bool Equals(DrawingValue? other)
    {
        return ReferenceEquals(this, other)
               || other is not null && Shapes.SequenceEqual(other.Shapes);
    }

    public override int GetHashCode()
    {
        var hash = new HashCode();
        foreach (var shape in Shapes)
            hash.Add(shape);
        return hash.ToHashCode();
    }

    private static bool ValidShape(DrawingShape shape)
    {
        return shape switch
        {
            DrawingRectangle rectangle => ValidPoint(rectangle.Position)
                                          && ValidSize(rectangle.Width) && ValidSize(rectangle.Height),
            DrawingCircle circle => ValidPoint(circle.Center) && ValidSize(circle.Radius),
            DrawingLine line => ValidPoint(line.Start) && ValidPoint(line.End) && ValidSize(line.StrokeWidth),
            null => false
        };
    }

    private static bool ValidSize(float size)
    {
        return size is > 0 and <= 32768;
    }

    private static bool ValidPoint(DrawingPoint point)
    {
        return point.X is >= -32768 and <= 32768
               && point.Y is >= -32768 and <= 32768;
    }
}