import bpy,sys,math,mathutils
V=mathutils.Vector; Q=mathutils.Quaternion; M=mathutils.Matrix
# blender -b --factory-startup -P mixamo.py -- entrada.glb saida.glb pasta_dos_fbx [clips]
# Com os nomes de clips, só eles são trocados; o vilão: parado andando correndo.
old,out,S_,*only=sys.argv[sys.argv.index('--')+1:]
bpy.ops.wm.read_factory_settings(use_empty=True); S=bpy.context.scene; S.render.fps=30
bpy.ops.import_scene.gltf(filepath=old)
arm=next(o for o in bpy.data.objects if o.type=='ARMATURE'); ad=arm.animation_data
A=arm.matrix_world.to_quaternion()
MAP={'pelvis':'Hips','spine_01':'Spine','spine_02':'Spine1','spine_03':'Spine2','neck_01':'Neck','head':'Head'}
for s,n in (('l','Left'),('r','Right')):
    for t,m in (('clavicle','Shoulder'),('upperarm','Arm'),('lowerarm','ForeArm'),('hand','Hand'),('thigh','UpLeg'),('calf','Leg'),('foot','Foot'),('ball','ToeBase')): MAP[f'{t}_{s}']=n+m
    for f in ('index','middle','ring','pinky','thumb'):
        for i in (1,2,3): MAP[f'{f}_0{i}_{s}']=f'{n}Hand{f.title()}{i}'
CHILD={}
for s in 'lr':
    CHILD.update({f'clavicle_{s}':f'upperarm_{s}',f'upperarm_{s}':f'lowerarm_{s}',f'lowerarm_{s}':f'hand_{s}',f'hand_{s}':f'middle_01_{s}',f'thigh_{s}':f'calf_{s}',f'calf_{s}':f'foot_{s}'})
    for f in ('index','middle','ring','pinky','thumb'): CHILD.update({f'{f}_01_{s}':f'{f}_02_{s}',f'{f}_02_{s}':f'{f}_03_{s}'})
order=[]
def walk(b):
    order.append(b.name); [walk(c) for c in b.children]
[walk(b) for b in arm.data.bones if not b.parent]
def use(a):
    ad.action=a
    if a.slots: ad.action_slot=a.slots[0]
def lead(a,frames):
    use(a); out=[]
    for f in frames:
        S.frame_set(int(f)); P=arm.matrix_world
        out.append((P@arm.pose.bones['foot_l'].head).y-(P@arm.pose.bones['foot_r'].head).y)
    return out
for t in list(ad.nla_tracks): t.mute=True
def convert(name,fbx):
    old_a=bpy.data.actions[name]; s0,e0=old_a.frame_range
    moves='andando' in name or name=='correndo'
    ref=lead(old_a,[s0+(e0-s0)*i/40 for i in range(40)]); ref_phase=ref.index(max(ref))/40
    ad.action=None
    for pb in arm.pose.bones: pb.matrix_basis=M.Identity(4)
    before=set(bpy.data.objects); acts=set(bpy.data.actions)
    bpy.ops.import_scene.fbx(filepath=S_+'/'+fbx); S.render.fps=30
    new=set(bpy.data.objects)-before; src=next(o for o in new if o.type=='ARMATURE')
    src.matrix_world=M.Rotation(math.pi,4,'Z')@src.matrix_world; bpy.context.view_layer.update()
    W=src.matrix_world.copy(); name_of={b.name.split(':')[-1]:b.name for b in src.data.bones}
    s,e=map(int,src.animation_data.action.frame_range); data=[]
    for f in range(s,e+1):
        S.frame_set(f)
        data.append({k:(W@src.pose.bones[name_of[v]].matrix).to_quaternion() for k,v in MAP.items() if v in name_of}|{'_hips':W@src.pose.bones[name_of['Hips']].head,'_line':W@src.pose.bones[name_of['LeftUpLeg']].head-W@src.pose.bones[name_of['RightUpLeg']].head})
    rest={k:(W@src.data.bones[name_of[v]].matrix_local) for k,v in MAP.items() if v in name_of}
    if name=='agachado':
        # A origem fica de costas (encostado numa cobertura): vira o quadril para a frente.
        line=sum((d['_line'] for d in data),V()); goal=A@(arm.data.bones['thigh_l'].head_local-arm.data.bones['thigh_r'].head_local)
        turn=Q((0,0,1),math.atan2(goal.y,goal.x)-math.atan2(line.y,line.x))
        base=data[0]['_hips'].copy()
        for d in data:
            for k in list(d):
                if not k.startswith('_'): d[k]=turn@d[k]
            d['_hips']=base+turn@(d['_hips']-base)
        print('GIRO',round(math.degrees(turn.angle),1))
    # Agachado o pescoço da origem torce demais: aproxima da posição de repouso, olhando à frente.
    keep={'agachado':0.0,'agachado_andando':0.35}.get(name)
    if keep is not None:
        for d in data:
            for k in ('neck_01','head'): d[k]=rest[k].to_quaternion().slerp(d[k],keep)
    C={}
    for k in order:
        c=CHILD.get(k)
        if c and c in rest and k in rest:
            td=A@(arm.data.bones[c].head_local-arm.data.bones[k].head_local); sd=rest[c].translation-rest[k].translation
            C[k]=td.rotation_difference(sd)
        elif k.split('_')[0] in ('index','middle','ring','pinky','thumb'): C[k]=C.get(arm.data.bones[k].parent.name,Q())
        else: C[k]=Q()
    ratio=(arm.matrix_world@arm.data.bones['pelvis'].head_local).z/rest['pelvis'].translation.z
    drift=data[-1]['_hips']-data[0]['_hips']; metres=V((drift.x,drift.y,0)).length*ratio
    n=len(data)-1; mid=sum((d['_hips'] for d in data[:n]),V())/n-drift*(n-1)/(2*n)
    for o in new: bpy.data.objects.remove(o)
    for a in set(bpy.data.actions)-acts: bpy.data.actions.remove(a)
    old_a.name=name+'_velho'
    act=bpy.data.actions.new(name); ad.action=act
    def key(i,frame):
        d=data[i]; pose={}
        for k in order:
            b=arm.data.bones[k]; pb=arm.pose.bones[k]; R=b.matrix_local.to_quaternion()
            p=b.parent
            base=(pose[p.name]@p.matrix_local.to_quaternion().inverted()@R) if p else R
            if k in d: T=A.inverted()@(d[k]@rest[k].to_quaternion().inverted()@C[k]@A@R)
            else: T=base
            pose[k]=T; pb.rotation_mode='QUATERNION'; q=base.inverted()@T
            if frame>1 and pb.rotation_quaternion.dot(q)<0: q.negate()
            pb.rotation_quaternion=q; pb.keyframe_insert('rotation_quaternion',frame=frame)
            if k=='pelvis':
                h=d['_hips']-drift*(i/n)-mid
                head=arm.matrix_world@b.head_local
                pos=V((head.x+h.x*ratio,head.y+h.y*ratio,(d['_hips'].z-drift.z*i/n)*ratio))
                pb.location=R.inverted()@(arm.matrix_world.inverted()@pos-b.head_local); pb.keyframe_insert('location',frame=frame)
    for i in range(n): key(i,i+1)
    key(0,n+1)
    cur=lead(act,range(1,n+1)); shift=(cur.index(max(cur))-round(ref_phase*n))%n if moves else 0
    for i in range(n): key((i+shift)%n,i+1)
    key(shift,n+1)
    if moves: act['metros']=metres
    xy=[]
    for f in range(1,n+2):
        S.frame_set(f); h=arm.matrix_world@arm.pose.bones['pelvis'].head; xy.append(h.copy())
    print('PELVE',name,'max passo/quadro',round(max((xy[i+1]-xy[i]).length for i in range(n)),3),'faixa y',round(min(p.y for p in xy),2),round(max(p.y for p in xy),2))
    bpy.data.actions.remove(old_a)
    ad.action=None; t=ad.nla_tracks.new(); t.name=name; t.strips.new(name,1,act); t.mute=True
    print('CLIP',name,'metros',round(metres,2),'frames',n+1,'shift',shift)
CLIPS={'parado':'Breathing Idle.fbx','andando':'walking.fbx','correndo':'running.fbx','agachado':'idle (4).fbx','agachado_andando':'Sneak Walk.fbx'}
CLIPS={k:v for k,v in CLIPS.items() if not only or k in only}
for t in list(ad.nla_tracks):
    if t.name in CLIPS: ad.nla_tracks.remove(t)
for k,v in CLIPS.items(): convert(k,v)
for pb in arm.pose.bones: pb.matrix_basis=M.Identity(4)
ad.action=None
for t in ad.nla_tracks: t.mute=False
for o in list(bpy.data.objects):
    if o.name.startswith('Ico'): bpy.data.objects.remove(o)
bpy.ops.export_scene.gltf(filepath=out,export_format='GLB',export_extras=True,export_animation_mode='ACTIONS')
