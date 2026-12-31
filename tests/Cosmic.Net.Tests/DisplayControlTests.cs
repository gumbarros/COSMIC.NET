using Cosmic.Net.Controls;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Tests;

internal static class DisplayControlTests
{
    internal static void Run()
    {
        var initialShape = new DrawingCircle(new DrawingPoint(10, 10), 5, new DrawingColor(255, 30, 20));
        DrawingShape[] drawing = [initialShape];
        var canvas = new Canvas { Shapes = drawing };
        drawing[0] = new DrawingCircle(new DrawingPoint(10, 10), 10, new DrawingColor(0, 220, 0));
        Check(canvas.Shapes.Single() is DrawingCircle circle && circle == initialShape,
            "the canvas owns a snapshot of the shape list");
        try
        {
            canvas.Shapes = [new DrawingCircle(new DrawingPoint(10, 10), float.NaN, new DrawingColor(255, 0, 0))];
            throw new InvalidOperationException("Nonfinite coordinates should fail.");
        }
        catch (ProtocolException)
        {
            Check(canvas.Shapes.Single() is DrawingCircle afterFailure && afterFailure == initialShape,
                "invalid geometry preserves the drawing");
        }

        var calendar = new Calendar { SelectedDate = new DateOnly(2028, 1, 31) };
        var window = new Window
        {
            Id = "org.example.CosmicNetHello",
            Content = new StackPanel { Children = { calendar, canvas } }
        };
        window.Attach(new Session(window));
        var acknowledged = TreeSnapshot.Capture(window);
        var notifications = 0;
        calendar.OnSelectedDateChanged = date =>
        {
            Check(calendar.SelectedDate == date, "calendar callback observes the new date");
            notifications++;
        };

        calendar.SelectedDate = new DateOnly(2028, 3, 1);
        canvas.Shapes = [initialShape with { }];
        var pending = TreeSnapshot.Capture(window);
        Check(notifications == 0 && pending.Diff(acknowledged, window.NodeId).Single() is SetRecord
        {
            Property: PropertyId.CalendarDate,
            Value: CalendarDateValue { Value.Month: 3 }
        }, "programmatic date changes are silent and an equal drawing does not need a patch");

        var clicked = new DateOnly(2028, 1, 15);
        acknowledged.AcceptValueChange(calendar.NodeId, PropertyId.CalendarDate, new CalendarDateValue(clicked), null);
        calendar.ApplyDateChange(clicked);
        var updated = TreeSnapshot.Capture(window);
        Check(notifications == 1 && updated.Diff(pending, window.NodeId).Single() is SetRecord
        {
            Property: PropertyId.CalendarDate,
            Value: CalendarDateValue { Value.Day: 15 }
        }, "native date selection reconciles after a pending managed write");
        window.Detach();
    }

    private static void Check(bool condition, string subject)
    {
        if (!condition)
            throw new InvalidOperationException($"Display control check failed: {subject}.");
    }
}