use super::*;
use fgui_model::StructOp;
impl Workspace {
    fn layout_op(&self, op: &str) -> Result<StructOp, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let e = &self.entries[doc.entry];
        Ok(StructOp {
            package: self.project.packages[e.package].info.dir.clone(),
            component: e.id.clone(),
            op: op.into(),
            ..Default::default()
        })
    }
    pub fn set_relation(&mut self, target: &str, side: &str, percent: bool) -> Result<(), String> {
        self.relation(
            target,
            &format!("{side}{}", if percent { "%" } else { "" }),
            false,
        )
    }
    pub fn relation(&mut self, target: &str, side: &str, remove: bool) -> Result<(), String> {
        let mut op = self.layout_op(if remove { "unrelate" } else { "relation" })?;
        let doc = self.doc().unwrap();
        if doc.selection().len() != 1 {
            return Err("请单选一个元素".into());
        }
        op.element = doc.elements[doc.node].id.clone();
        op.name = Some(target.into());
        op.kind = Some(side.into());
        self.apply(vec![Command::Struct(op)], None)
    }
    pub fn resize_root(&mut self, size: [i32; 2]) -> Result<(), String> {
        let mut op = self.layout_op("resize_layout")?;
        op.name = Some(format!("{},{}", size[0], size[1]));
        self.apply(vec![Command::Struct(op)], None)
    }
    pub fn layout_preview(&self, size: [i32; 2]) -> Result<fgui_render::Frame, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let e = &self.entries[doc.entry];
        let pkg = &self.project.packages[e.package];
        let (mut comp, files) = self
            .project
            .load_component_snapshot(pkg, &e.id)
            .map_err(|e| e.to_string())?;
        if files != doc.files {
            return Err("工程文件已修改，请重新打开".into());
        }
        comp.resize_layout(size).map_err(|e| e.to_string())?;
        fgui_render::Renderer::default().render_component(&self.project, pkg, &comp, &doc.pages)
    }
}
