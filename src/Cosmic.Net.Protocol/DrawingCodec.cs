namespace Cosmic.Net.Protocol;

public static partial class ProtocolCodec
{
    private static void EncodeDrawing(List<byte> bytes, DrawingValue value)
    {
        U16(bytes, (ushort)value.Shapes.Count);
        foreach (var shape in value.Shapes)
            switch (shape)
            {
                case DrawingRectangle rectangle:
                    EncodeDrawingHeader(bytes, 1, rectangle.Color);
                    EncodeDrawingPoint(bytes, rectangle.Position);
                    U32(bytes, BitConverter.SingleToUInt32Bits(rectangle.Width));
                    U32(bytes, BitConverter.SingleToUInt32Bits(rectangle.Height));
                    break;
                case DrawingCircle circle:
                    EncodeDrawingHeader(bytes, 2, circle.Color);
                    EncodeDrawingPoint(bytes, circle.Center);
                    U32(bytes, BitConverter.SingleToUInt32Bits(circle.Radius));
                    break;
                case DrawingLine line:
                    EncodeDrawingHeader(bytes, 3, line.Color);
                    EncodeDrawingPoint(bytes, line.Start);
                    EncodeDrawingPoint(bytes, line.End);
                    U32(bytes, BitConverter.SingleToUInt32Bits(line.StrokeWidth));
                    break;
                default:
                    throw new ProtocolException("Unknown drawing shape.");
            }
    }

    private static void EncodeDrawingHeader(List<byte> bytes, byte tag, DrawingColor color)
    {
        bytes.Add(tag);
        bytes.Add(color.Red);
        bytes.Add(color.Green);
        bytes.Add(color.Blue);
        bytes.Add(color.Alpha);
    }

    private static void EncodeDrawingPoint(List<byte> bytes, DrawingPoint point)
    {
        U32(bytes, BitConverter.SingleToUInt32Bits(point.X));
        U32(bytes, BitConverter.SingleToUInt32Bits(point.Y));
    }

    private ref partial struct Cursor
    {
        public DrawingValue Drawing()
        {
            int count = U16();
            if (count > DrawingValue.MaxShapes || count > (data.Length - offset) / 17)
                throw new ProtocolException("Invalid drawing shape count.");
            var shapes = new DrawingShape[count];
            for (var i = 0; i < count; i++)
            {
                var header = Take(5);
                var color = new DrawingColor(header[1], header[2], header[3], header[4]);
                shapes[i] = header[0] switch
                {
                    1 => new DrawingRectangle(DrawingPoint(), Float32(), Float32(), color),
                    2 => new DrawingCircle(DrawingPoint(), Float32(), color),
                    3 => new DrawingLine(DrawingPoint(), DrawingPoint(), Float32(), color),
                    _ => throw new ProtocolException("Unknown drawing shape.")
                };
            }

            return new DrawingValue(shapes);
        }

        private DrawingPoint DrawingPoint()
        {
            return new DrawingPoint(Float32(), Float32());
        }
    }
}