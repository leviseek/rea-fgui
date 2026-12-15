use super::*;
use fgui_model::{Component, StructOp};
impl Workspace {
    pub fn motion_op(
        &self,
        action: &str,
        name: &str,
        index: usize,
        value: &str,
    ) -> Result<StructOp, String> {
        let mut op = self.structural_op("motion")?;
        op.kind = Some(action.into());
        op.element = name.into();
        op.index = Some(index);
        op.name = Some(value.into());
        Ok(op)
    }
    pub fn motion_draft(&self, op: &StructOp) -> Result<Component, String> {
        let mut base = self.doc().ok_or("未打开组件")?.motion_snapshot(self)?;
        base.edit_motion(op).map_err(|e| e.to_string())?;
        Ok(base)
    }
    pub fn save_motion(&mut self, op: StructOp) -> Result<(), String> {
        let expected = self.structural_op("motion")?;
        if op.op != "motion" || op.component != expected.component || op.package != expected.package
        {
            return Err("动效所属文档已改变".into());
        }
        self.apply(vec![Command::Struct(op)], None)
    }
}
