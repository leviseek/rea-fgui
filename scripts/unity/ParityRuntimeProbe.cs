using System;
using System.IO;
using System.Reflection;
using FairyGUI;
using UnityEngine;

// Invoke from a fresh Unity Play Mode session on the main thread. Load only trusted captures.
public static class ParityRuntimeProbe
{
    static object Load(string name, string extension, Type type, out DestroyMethod destroy)
    {
        destroy = DestroyMethod.Destroy;
        if (type != typeof(Texture2D) || extension != ".png")
            throw new NotSupportedException(name + extension);
        var texture = new Texture2D(2, 2, TextureFormat.RGBA32, false);
        if (!ImageConversion.LoadImage(texture, File.ReadAllBytes(name + extension)))
            throw new InvalidDataException(name);
        return texture;
    }

    static void Add(string directory, string package)
    {
        string prefix = Path.Combine(directory, package);
        if (UIPackage.GetByName(package) != null) throw new InvalidOperationException("Already loaded: " + package);
        if (UIPackage.AddPackage(File.ReadAllBytes(prefix + "_fui.bytes"), prefix, Load) == null)
            throw new InvalidDataException(prefix);
    }

    static int Verify(GComponent component, string url, Type expected)
    {
        if (component == null || component.GetType() != expected || component.resourceURL != url)
            throw new InvalidOperationException("Unexpected factory: " + url);
        try
        {
            int count = 0;
            foreach (var field in expected.GetFields(BindingFlags.Public | BindingFlags.Instance | BindingFlags.DeclaredOnly))
            {
                if (!field.Name.StartsWith("m_", StringComparison.Ordinal)) continue;
                var name = field.Name == "m_scaleMode_2" ? "scaleMode" : field.Name.Substring(2);
                object item = field.FieldType == typeof(Controller)
                    ? (object)component.GetController(name) : component.GetChild(name);
                if (item == null || !ReferenceEquals(item, field.GetValue(component)))
                    throw new InvalidOperationException(expected.Name + "." + field.Name);
                count++;
            }
            return count;
        }
        finally { component.Dispose(); }
    }

    public static void Run(string basicDirectory, string builderDirectory)
    {
        if (!Application.isPlaying) throw new InvalidOperationException("Requires Unity Play Mode");
        Parity.Basic.BasicBinder.BindAll();
        Parity.Builder.BuilderBinder.BindAll();
        Add(basicDirectory, "Basic");
        Add(builderDirectory, "Builder");
        int fields = Verify(Parity.Basic.UI_XYInput.CreateInstance(), Parity.Basic.UI_XYInput.URL,
            typeof(Parity.Basic.UI_XYInput));
        fields += Verify(Parity.Builder.UI_ImagePropsPanel.CreateInstance(), Parity.Builder.UI_ImagePropsPanel.URL,
            typeof(Parity.Builder.UI_ImagePropsPanel));
        fields += Verify(Parity.Builder.UI_ProjectSettings_adaptation.CreateInstance(),
            Parity.Builder.UI_ProjectSettings_adaptation.URL, typeof(Parity.Builder.UI_ProjectSettings_adaptation));
        if (fields != 22) throw new InvalidOperationException("Unexpected member count: " + fields);
        Debug.Log("REA runtime PASS: 3 components, 22 members");
    }
}
