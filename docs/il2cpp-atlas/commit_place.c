
void FUN_1803aa050(longlong param_1,undefined8 param_2)

{
  uint uVar1;
  longlong lVar2;
  longlong lVar3;
  longlong lVar4;
  char cVar5;
  undefined8 uVar6;
  int iVar7;
  int iVar8;
  
  if (DAT_18297ccca == '\0') {
    thunk_FUN_1802243f0(&DAT_182810bb8);
    thunk_FUN_1802243f0(&DAT_182810e08);
    thunk_FUN_1802243f0(&DAT_182810f28);
    thunk_FUN_1802243f0(&DAT_182810fb8);
    DAT_18297ccca = '\x01';
  }
  if (*(longlong *)(param_1 + 0x28) != 0) {
    iVar8 = *(int *)(*(longlong *)(param_1 + 0x28) + 0x18);
    iVar7 = 0;
    if (0 < iVar8) {
      do {
        if (*(longlong *)(param_1 + 0x28) == 0) goto LAB_1803aa195;
        uVar6 = FUN_180ca5080(*(longlong *)(param_1 + 0x28),iVar7,DAT_182810fb8);
        cVar5 = FUN_1803aa730(param_1,uVar6,param_2,0);
        if (cVar5 != '\0') {
          if (*(longlong *)(param_1 + 0x28) == 0) goto LAB_1803aa195;
          FUN_180c9be30(*(longlong *)(param_1 + 0x28),iVar7,DAT_182810e08);
          iVar7 = iVar7 + -1;
          iVar8 = iVar8 + -1;
        }
        iVar7 = iVar7 + 1;
      } while (iVar7 < iVar8);
    }
    FUN_1803aa1b0(param_1,0);
    lVar4 = DAT_182810bb8;
    lVar2 = *(longlong *)(param_1 + 0x20);
    if (lVar2 != 0) {
      *(int *)(lVar2 + 0x1c) = *(int *)(lVar2 + 0x1c) + 1;
      lVar3 = *(longlong *)(lVar2 + 0x10);
      uVar1 = *(uint *)(lVar2 + 0x18);
      if (lVar3 != 0) {
        if (uVar1 < *(uint *)(lVar3 + 0x18)) {
          *(uint *)(lVar2 + 0x18) = uVar1 + 1;
          if (*(uint *)(lVar3 + 0x18) <= uVar1) {
                    /* WARNING: Subroutine does not return */
            FUN_18020e260();
          }
          *(undefined8 *)(lVar3 + 0x20 + (longlong)(int)uVar1 * 8) = param_2;
          FUN_18020d3e0(lVar3 + 0x20 + (longlong)(int)uVar1 * 8,param_2);
        }
        else {
          FUN_180ced120(lVar2,param_2,
                        *(undefined8 *)(*(longlong *)(*(longlong *)(lVar4 + 0x20) + 0xc0) + 0x70));
        }
        return;
      }
    }
  }
LAB_1803aa195:
                    /* WARNING: Subroutine does not return */
  FUN_18020e270();
}

