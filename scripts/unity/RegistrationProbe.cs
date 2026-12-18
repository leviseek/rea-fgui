using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using FairyGUI;

// SDK 5.1.0: inspect its real managed registrations without constructing Unity objects.
public static class RegistrationProbe
{
    public static void Main(string[] args)
    {
        var asm = Assembly.LoadFrom(System.IO.Path.GetFullPath(args[0]));
        var types = asm.GetTypes();
        var classes = types.Where(t => t.Name.StartsWith("UI_", StringComparison.Ordinal)).ToArray();
        var registry = (IDictionary<string, UIObjectFactory.GComponentCreator>)typeof(UIObjectFactory)
            .GetField("packageItemExtensions", BindingFlags.Static | BindingFlags.NonPublic).GetValue(null);
        if (registry.Count != 0) throw new Exception("Expected an empty registry");
        foreach (var type in types.Where(t => t.Name.EndsWith("Binder", StringComparison.Ordinal)))
        {
            type.GetMethod("BindAll").Invoke(null, null);
            Console.WriteLine("binder " + type.FullName);
        }
        if (classes.Length == 0 || registry.Count != classes.Length) throw new Exception("Incomplete registry");
        foreach (var type in classes.OrderBy(t => t.FullName, StringComparer.Ordinal))
        {
            string url = (string)type.GetField("URL").GetRawConstantValue();
            var creator = registry[url];
            // The SDK's Type overload captures the class in the registered delegate.
            var captured = creator.Target.GetType().GetFields(BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic)
                .Single(f => f.FieldType == typeof(Type)).GetValue(creator.Target);
            if (!typeof(GComponent).IsAssignableFrom(type) || !type.Equals(captured))
                throw new Exception("Wrong factory for " + url);
            Console.WriteLine("class " + url + " " + type.FullName);
        }
    }
}
