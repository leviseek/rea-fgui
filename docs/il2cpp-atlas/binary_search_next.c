
int FUN_1803a3930(longlong param_1,char param_2)

{
  int iVar1;
  int iVar2;
  float fVar3;
  
  if (DAT_18297ccc3 == '\0') {
    thunk_FUN_1802243f0(&DAT_1827d3858);
    DAT_18297ccc3 = '\x01';
  }
  if (*(int *)(param_1 + 0x1c) < *(int *)(param_1 + 0x20)) {
    if (param_2 == '\0') {
      *(int *)(param_1 + 0x20) = *(int *)(param_1 + 0x24) + -1;
    }
    else {
      *(int *)(param_1 + 0x1c) = *(int *)(param_1 + 0x24) + 1;
    }
    iVar2 = *(int *)(param_1 + 0x1c);
    iVar1 = *(int *)(param_1 + 0x20);
    *(int *)(param_1 + 0x24) = *(int *)(param_1 + 0x20) + *(int *)(param_1 + 0x1c) >> 1;
    if (*(int *)(DAT_1827d3858 + 0xe0) == 0) {
      il2cpp_runtime_class_init();
    }
    iVar2 = iVar2 - iVar1;
    iVar1 = -iVar2;
    if (iVar1 < 0) {
      iVar1 = iVar2;
    }
    if (*(int *)(param_1 + 0x18) <= iVar1) {
      if (*(char *)(param_1 + 0x28) != '\0') {
        fVar3 = (float)FUN_1802d53c0(0x40000000);
        return (int)fVar3;
      }
      if (*(char *)(param_1 + 0x29) == '\0') {
        return *(int *)(param_1 + 0x24);
      }
      return *(int *)(param_1 + 0x24) * 4;
    }
  }
  return -1;
}

