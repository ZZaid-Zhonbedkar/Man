mod expression;
use expression::{can_assign, parse as parse_expression, Typed};
use std::{env, fs, path::{Path, PathBuf}, process::{Command, ExitCode}};

type Types = std::collections::HashMap<String, String>;
type Names = std::collections::HashSet<String>;

struct Function { params: Vec<(String, String)>, ret: String, lines: Vec<(usize, String)> }

fn declaration(line: &str, line_no: usize) -> Result<Option<(String, String, String, bool)>, String> {
    let (rest,mov)=if let Some(r)=line.strip_prefix("let "){
        if let Some(r)=r.strip_prefix("MOV "){(r,true)}else{(r,false)}
    } else if let Some(r)=line.strip_prefix("const "){(r,false)}
    else if let Some(r)=line.strip_prefix("final "){(r,false)}
    else{return Ok(None)};
    let Some(rest)=rest.strip_prefix("sys.") else{return Err(format!("line {line_no}: expected a sys.TYPE declaration"));};
    let (ty,rest)=split_decl_type(rest).ok_or_else(||format!("line {line_no}: expected a type and variable name"))?;
    let (name,value)=rest.split_once('=').ok_or_else(||format!("line {line_no}: expected '=' and an initial value"))?;
    let name=name.trim(); let value=unwrap_op(value.trim());
    if !valid_ident(name){return Err(format!("line {line_no}: invalid variable name '{name}'"));}
    let semantic_ty=if let Some(inner)=ty.strip_prefix("tuple(").and_then(|x|x.strip_suffix(')')){
        let elements=split_values(inner).into_iter().map(|t|t.strip_prefix("sys.").unwrap_or(&t).to_string()).collect::<Vec<_>>();
        if elements.is_empty()||elements.iter().any(|t|!supported_type(t)){return Err(format!("line {line_no}: tuple needs one or more supported scalar types"));}
        format!("tuple:{}",elements.join(":"))
    }else if let Some((element,size))=array_type(ty){
        if !supported_type(element){return Err(format!("line {line_no}: unsupported array element type sys.{element}"));}
        if size==0||size>1_000_000{return Err(format!("line {line_no}: fixed array size must be between 1 and 1000000"));}
        format!("array:{element}:{size}")
    }else if !supported_type(ty)&&valid_ident(ty){
        format!("struct:{ty}")
    }else{
        if !supported_type(ty){return Err(format!("line {line_no}: unsupported type sys.{ty}"));}
        validate_integer_literal(ty,value,line_no)?;ty.to_string()
    };
    Ok(Some((semantic_ty,name.to_string(),value.to_string(),mov)))
}

fn split_decl_type(s:&str)->Option<(&str,&str)>{
    let(mut depth,mut bracket)=(0i32,0i32);
    for (i,c) in s.char_indices(){
        match c{'('=>depth+=1,')'=>depth-=1,'['=>bracket+=1,']'=>bracket-=1,_=>{}}
        if c.is_whitespace()&&depth==0&&bracket==0{return Some((s[..i].trim(),s[i..].trim()));}
    }
    None
}
fn array_type(t:&str)->Option<(&str,usize)>{
    let (element,size)=t.split_once('[')?;let size=size.strip_suffix(']')?.parse().ok()?;Some((element,size))
}
fn array_parts(t:&str)->Option<(&str,usize)>{let mut p=t.split(':');if p.next()?!="array"{return None;}Some((p.next()?,p.next()?.parse().ok()?))}
fn tuple_parts(ty:&str)->Option<Vec<&str>>{let fields=ty.strip_prefix("tuple:")?;Some(fields.split(':').collect())}
fn c_decl(name:&str,ty:&str)->String{
    if let Some((element,size))=array_parts(ty){format!("{} {name}[{size}]",c_type(element))}
    else if let Some(fields)=tuple_parts(ty){format!("struct {{ {} }} {name}",fields.iter().enumerate().map(|(i,t)|format!("{} _{i};",c_type(t))).collect::<Vec<_>>().join(" "))}
    else if let Some(name_ty)=ty.strip_prefix("struct:"){format!("struct Man_{name_ty} {name}")}
    else{format!("{} {name}",c_type(ty))}
}
fn split_values(s:&str)->Vec<String>{let(mut depth,mut quote,mut escaped)=(0i32,None,false);let mut out=Vec::new();let mut start=0;for(i,c)in s.char_indices(){if let Some(q)=quote{if escaped{escaped=false;}else if c=='\\'{escaped=true;}else if c==q{quote=None;}continue;}if c=='"'||c=='\''{quote=Some(c);}else if c=='('||c=='['||c=='{'{depth+=1;}else if c==')'||c==']'||c=='}'{depth-=1;}else if c==','&&depth==0{out.push(s[start..i].trim().to_string());start=i+1;}}if start<s.len()||!s.trim().is_empty(){out.push(s[start..].trim().to_string());}out}
fn supported_type(t:&str)->bool{matches!(t,"int"|"float"|"str"|"bool"|"obj"|"i8"|"u8"|"i16"|"u16"|"i32"|"u32"|"i64"|"u64"|"f32"|"f64"|"char")}

fn visit_struct(name:&str,structs:&std::collections::HashMap<String,Vec<(String,String)>>,marks:&mut std::collections::HashMap<String,u8>,order:&mut Vec<String>)->Result<(),String>{
    match marks.get(name).copied(){Some(2)=>return Ok(()),Some(1)=>return Err(format!("struct '{name}' has a recursive by-value layout")),_=>{}}
    marks.insert(name.to_string(),1);
    if let Some(fields)=structs.get(name){for (_,ty) in fields{if structs.contains_key(ty){visit_struct(ty,structs,marks,order)?;}}}
    marks.insert(name.to_string(),2);order.push(name.to_string());Ok(())
}
fn compile_struct_initializer(name:&str,src:&str,types:&Types,line:usize)->Result<String,String>{
    let Some(meta)=types.get(&format!("@struct:{name}")) else{return Err(format!("line {line}: unknown struct type '{name}'"));};
    let prefix=format!("{name} {{");let Some(body)=src.trim().strip_prefix(&prefix).and_then(|x|x.strip_suffix('}')) else{return Err(format!("line {line}: expected {name} {{ field: value, ... }} initializer"));};
    let fields=meta.split(',').filter_map(|part|part.split_once(':')).map(|(n,t)|(n.to_string(),t.to_string())).collect::<Vec<_>>();
    let mut values=std::collections::HashMap::new();
    for item in split_values(body){let Some((field,expr))=item.split_once(':') else{return Err(format!("line {line}: expected field: value in struct initializer"));};let field=field.trim();if values.insert(field.to_string(),expr.trim().to_string()).is_some(){return Err(format!("line {line}: duplicate struct field '{field}'"));}}
    if values.len()!=fields.len(){return Err(format!("line {line}: struct '{name}' initializer must provide every field exactly once"));}
    let mut init=Vec::new();
    for (field,ty) in fields{let Some(value)=values.get(&field) else{return Err(format!("line {line}: missing struct field '{field}'"));};
        if let Some(nested)=ty.strip_prefix("struct:"){init.push(format!(".{field} = {}",compile_struct_initializer(nested,value,types,line)?));}
        else{let expr=parse_expression(value,types,line)?;if !can_assign(&ty,&expr,value){return Err(format!("line {line}: field '{field}' expects sys.{ty}, got sys.{}",expr.ty));}init.push(format!(".{field} = {}",expr.c));}
    }
    Ok(format!("(struct Man_{name}){{ {} }}",init.join(", ")))
}

fn c_type(ty:&str)->&'static str{
    match ty{
        "void"=>"void",
        "int"|"i64"=>"int64_t","i8"=>"int8_t","i16"=>"int16_t","i32"=>"int32_t",
        "u8"=>"uint8_t","u16"=>"uint16_t","u32"=>"uint32_t","u64"=>"uint64_t",
        "float"|"f64"=>"double","f32"=>"float","char"=>"char",
        "str"|"obj"=>"const char *","bool"=>"int",_=>"int64_t"
    }
}

fn validate_integer_literal(ty:&str,value:&str,line_no:usize)->Result<(),String>{
    let signed=match ty{
        "i8"=>Some((i8::MIN as i128,i8::MAX as i128)),
        "i16"=>Some((i16::MIN as i128,i16::MAX as i128)),
        "i32"=>Some((i32::MIN as i128,i32::MAX as i128)),
        "i64"|"int"=>Some((i64::MIN as i128,i64::MAX as i128)),
        _=>None
    };
    if let Some((min,max))=signed{
        if let Ok(n)=value.parse::<i128>(){if n<min||n>max{return Err(format!("line {line_no}: literal {value} is outside the range of sys.{ty}"));}}
        return Ok(());
    }
    let bits=match ty{"u8"=>Some(8),"u16"=>Some(16),"u32"=>Some(32),"u64"=>Some(64),_=>None};
    if let Some(bits)=bits{
        if value.starts_with('-'){return Err(format!("line {line_no}: negative literal {value} is invalid for sys.{ty}"));}
        if let Ok(n)=value.parse::<u128>(){
            let max=if bits==64{u64::MAX as u128}else{(1u128<<bits)-1};
            if n>max{return Err(format!("line {line_no}: literal {value} is outside the range of sys.{ty}"));}
        }
    }
    Ok(())
}

fn block_open(line:&str)->bool{
    line=="SCOPE {"||line=="DO {"||
    (line.starts_with("IF ")&&line.ends_with('{'))||
    (line.starts_with("ELSE ")&&line.ends_with('{'))||(line=="ELSE {")||
    (line.starts_with("SWITCH ")&&line.ends_with('{'))||
    (line.starts_with("WHILE ")&&line.ends_with('{'))||
    (line.starts_with("FOR (")&&line.ends_with('{'))
}
fn block_end(lines:&[(usize,String)],start:usize)->Result<usize,String>{
    let mut depth=1usize;let mut i=start+1;
    while i<lines.len(){if block_open(&lines[i].1){depth+=1;}else if lines[i].1=="}"{depth-=1;if depth==0{return Ok(i);}}i+=1;}
    Err(format!("line {}: unterminated block",lines[start].0))
}
fn case_header(s:&str)->bool{s=="DEFAULT:"||(s.starts_with("CASE ")&&s.ends_with(':'))}

fn split_for_header(line:&str)->Option<[String;3]>{
    let inner=line.strip_prefix("FOR (")?.strip_suffix(") {")?;
    let(mut depth,mut quote,mut escaped)=(0i32,None,false);let mut cuts=Vec::new();
    for(i,c)in inner.char_indices(){
        if let Some(q)=quote{if escaped{escaped=false;}else if c=='\\'{escaped=true;}else if c==q{quote=None;}continue;}
        if c=='('{depth+=1;}else if c==')'{depth-=1;}else if c==';'&&depth==0{cuts.push(i);}
    }
    if cuts.len()!=2{return None;}
    Some([inner[..cuts[0]].trim().into(),inner[cuts[0]+1..cuts[1]].trim().into(),inner[cuts[1]+1..].trim().into()])
}
fn validate_labels(lines:&[(usize,String)])->Result<(),String>{
    let mut scopes=Vec::<usize>::new();let mut next_scope=0usize;
    let mut labels=std::collections::HashMap::<String,(usize,Vec<usize>)>::new();
    let mut jumps=Vec::<(usize,String,Vec<usize>)>::new();
    for (line_no,line) in lines{
        if line=="}"{if scopes.pop().is_none(){return Err(format!("line {line_no}: unmatched closing brace"));}continue;}
        if block_open(line){next_scope+=1;scopes.push(next_scope);continue;}
        if let Some(name)=line.strip_prefix("LABEL ").and_then(|x|x.strip_suffix(':')){
            let name=name.trim();if !valid_ident(name){return Err(format!("line {line_no}: invalid label name"));}
            if labels.insert(name.into(),(*line_no,scopes.clone())).is_some(){return Err(format!("line {line_no}: duplicate label '{name}'"));}
        }
        if let Some(name)=line.strip_prefix("GOTO "){
            let name=name.trim().trim_end_matches(';');if !valid_ident(name){return Err(format!("line {line_no}: invalid GOTO target"));}
            jumps.push((*line_no,name.into(),scopes.clone()));
        }
    }
    if !scopes.is_empty(){return Err("unterminated block while checking labels".into());}
    for (line_no,target,scope) in jumps{
        let Some((_,target_scope))=labels.get(&target)else{return Err(format!("line {line_no}: unknown label '{target}'"));};
        if *target_scope!=scope{return Err(format!("line {line_no}: GOTO '{target}' crosses a lexical block boundary"));}
    }
    Ok(())
}

fn compile_lines(lines:&[(usize,String)], types:&mut Types, known:&mut Names, mutable:&mut Names, globals:&Names, functions:&std::collections::HashMap<String,Function>, global_init:bool,loop_depth:usize,break_depth:usize,return_type:Option<String>)->Result<String,String>{
    let mut out=String::new();
    let mut i=0;
    while i<lines.len() {
        let (line_no,line)=&lines[i];
        if line=="SCOPE {" {
            let end=block_end(lines,i)?;
            let nested=&lines[i+1..end];
            let mut nested_types=types.clone();let mut nested_known=known.clone();let mut nested_mutable=mutable.clone();
            out.push_str("  {\n");
            out.push_str(&compile_lines(nested,&mut nested_types,&mut nested_known,&mut nested_mutable,globals,functions,false,loop_depth,break_depth,return_type.clone())?);
            out.push_str("  }\n");i=end+1;continue;
        }
        if line.starts_with("IF ")&&line.ends_with('{'){
            let mut cursor=i;let mut first=true;let mut saw_else=false;
            loop{
                let (header_line,header)=&lines[cursor];
                let kind=if header.starts_with("ELSE IF "){"else_if"}else if header=="ELSE {"{"else"}else{"if"};
                if kind=="else"&&saw_else{return Err(format!("line {header_line}: duplicate ELSE branch"));}
                let condition=if kind=="if"{Some(header[3..header.len()-1].trim())}
                    else if kind=="else_if"{Some(header[8..header.len()-1].trim())}else{None};
                let condition_c=if let Some(condition)=condition{
                    let parsed=parse_expression(condition,types,*header_line)?;
                    if parsed.ty!="bool"{return Err(format!("line {header_line}: IF condition must have type sys.bool"));}
                    parsed.c
                }else{String::new()};
                let end=block_end(lines,cursor)?;
                if first{out.push_str(&format!("  if ({condition_c}) {{\n"));}
                else if kind=="else_if"{out.push_str(&format!("  else if ({condition_c}) {{\n"));}
                else{out.push_str("  else {\n");saw_else=true;}
                let mut branch_types=types.clone();let mut branch_known=known.clone();let mut branch_mutable=mutable.clone();
                out.push_str(&compile_lines(&lines[cursor+1..end],&mut branch_types,&mut branch_known,&mut branch_mutable,globals,functions,false,loop_depth,break_depth,return_type.clone())?);
                out.push_str("  }\n");cursor=end+1;first=false;
                if cursor<lines.len()&&(lines[cursor].1.starts_with("ELSE IF ")||lines[cursor].1=="ELSE {"){
                    if saw_else{return Err(format!("line {}: ELSE cannot follow an ELSE branch",lines[cursor].0));}
                    continue;
                }
                break;
            }
            i=cursor;continue;
        }
        if line.starts_with("ELSE") {return Err(format!("line {line_no}: ELSE must follow an IF branch"));}
        if line.starts_with("SWITCH ")&&line.ends_with('{'){
            let end=block_end(lines,i)?;
            let expr_src=line[7..line.len()-1].trim();let expr=parse_expression(expr_src,types,*line_no)?;
            if !matches!(expr.ty.as_str(),"int"|"i8"|"i16"|"i32"|"i64"|"u8"|"u16"|"u32"|"u64"|"char"){
                return Err(format!("line {line_no}: SWITCH value must have an integer or char type"));
            }
            out.push_str(&format!("  switch ({}) {{\n",expr.c));
            let mut cursor=i+1;let mut labels=std::collections::HashSet::new();let mut saw_default=false;
            while cursor<end{
                if lines[cursor].1.is_empty(){cursor+=1;continue;}
                let (case_line,arm)=&lines[cursor];
                if !case_header(arm){return Err(format!("line {case_line}: expected CASE value: or DEFAULT: in SWITCH"));}
                let label=if arm=="DEFAULT:"{
                    if saw_default{return Err(format!("line {case_line}: duplicate DEFAULT arm"));}
                    saw_default=true;"default".to_string()
                }else{
                    let raw=arm[5..arm.len()-1].trim();let normalized=raw.replace('_',"");
                    if normalized.parse::<i128>().is_err(){return Err(format!("line {case_line}: CASE labels must be integer literals"));}
                    if !labels.insert(normalized.clone()){return Err(format!("line {case_line}: duplicate CASE label {raw}"));}
                    format!("case {normalized}")
                };
                cursor+=1;let body_start=cursor;let mut nested=0usize;
                while cursor<end{
                    let statement=&lines[cursor].1;
                    if nested==0&&case_header(statement){break;}
                    if block_open(statement){nested+=1;}else if statement=="}"&&nested>0{nested-=1;}
                    cursor+=1;
                }
                let mut arm_types=types.clone();let mut arm_known=known.clone();let mut arm_mutable=mutable.clone();
                out.push_str(&format!("    {label}: {{\n"));
                out.push_str(&compile_lines(&lines[body_start..cursor],&mut arm_types,&mut arm_known,&mut arm_mutable,globals,functions,false,loop_depth,break_depth+1,return_type.clone())?);
                out.push_str("      break;\n    }\n");
            }
            out.push_str("  }\n");i=end+1;continue;
        }
        if line.starts_with("WHILE ")&&line.ends_with('{'){
            let condition=line[6..line.len()-1].trim();let cond=parse_expression(condition,types,*line_no)?;
            if cond.ty!="bool"{return Err(format!("line {line_no}: WHILE condition must have type sys.bool"));}
            let end=block_end(lines,i)?;let mut bt=types.clone();let mut bk=known.clone();let mut bm=mutable.clone();
            out.push_str(&format!("  while ({}) {{\n",cond.c));
            out.push_str(&compile_lines(&lines[i+1..end],&mut bt,&mut bk,&mut bm,globals,functions,false,loop_depth+1,break_depth+1,return_type.clone())?);
            out.push_str("  }\n");i=end+1;continue;
        }
        if line=="DO {"{
            let end=block_end(lines,i)?;
            if end+1>=lines.len()||!lines[end+1].1.starts_with("WHILE ")||lines[end+1].1.ends_with('{'){
                return Err(format!("line {line_no}: DO block must be followed by WHILE condition"));
            }
            let condition=lines[end+1].1.strip_prefix("WHILE ").unwrap().trim().trim_end_matches(';');
            let cond=parse_expression(condition,types,lines[end+1].0)?;
            if cond.ty!="bool"{return Err(format!("line {}: WHILE condition must have type sys.bool",lines[end+1].0));}
            let mut bt=types.clone();let mut bk=known.clone();let mut bm=mutable.clone();
            out.push_str("  do {\n");
            out.push_str(&compile_lines(&lines[i+1..end],&mut bt,&mut bk,&mut bm,globals,functions,false,loop_depth+1,break_depth+1,return_type.clone())?);
            out.push_str(&format!("  }} while ({});\n",cond.c));i=end+2;continue;
        }
        if line.starts_with("FOR (")&&line.ends_with('{'){
            let Some([init,condition,step])=split_for_header(line)else{return Err(format!("line {line_no}: FOR syntax is FOR (init; condition; step) {{"))};
            let mut ft=types.clone();let mut fk=known.clone();let mut fm=mutable.clone();
            let init_c=if init.is_empty(){String::new()}else if let Some((ty,name,value,mov))=declaration(&init,*line_no)?{
                let parsed=parse_expression(&value,types,*line_no)?;
                if !can_assign(&ty,&parsed,&value){return Err(format!("line {line_no}: cannot assign {} expression to sys.{ty}",parsed.ty));}
                ft.insert(name.clone(),ty.clone());fk.insert(name.clone());fm.remove(&name);if mov{fm.insert(name.clone());}
                format!("{} {name} = {}",c_type(&ty),parsed.c)
            }else if let Some((name,value))=init.split_once('='){
                let name=name.trim();let value=value.trim();
                if !fk.contains(name)||!fm.contains(name){return Err(format!("line {line_no}: FOR initializer must assign a mutable variable"));}
                let parsed=parse_expression(value,&ft,*line_no)?;
                let target=ft.get(name).map(String::as_str).unwrap_or("int");
                if !can_assign(target,&parsed,value){return Err(format!("line {line_no}: FOR initializer has incompatible type"));}
                format!("{name} = {}",parsed.c)
            }else{return Err(format!("line {line_no}: invalid FOR initializer"));};
            let cond_c=if condition.is_empty(){String::new()}else{
                let cond=parse_expression(&condition,&ft,*line_no)?;
                if cond.ty!="bool"{return Err(format!("line {line_no}: FOR condition must have type sys.bool"));}
                cond.c
            };
            let step_c=if step.is_empty(){String::new()}else{
                let Some((name,value))=step.split_once('=')else{return Err(format!("line {line_no}: FOR step must be an assignment"));};
                let name=name.trim();let value=value.trim();
                if !fk.contains(name)||!fm.contains(name){return Err(format!("line {line_no}: FOR step must assign a mutable variable"));}
                let parsed=parse_expression(value,&ft,*line_no)?;
                let target=ft.get(name).map(String::as_str).unwrap_or("int");
                if !can_assign(target,&parsed,value){return Err(format!("line {line_no}: FOR step has incompatible type"));}
                format!("{name} = {}",parsed.c)
            };
            let end=block_end(lines,i)?;let mut bt=ft.clone();let mut bk=fk.clone();let mut bm=fm.clone();
            out.push_str(&format!("  for ({init_c}; {cond_c}; {step_c}) {{\n"));
            out.push_str(&compile_lines(&lines[i+1..end],&mut bt,&mut bk,&mut bm,globals,functions,false,loop_depth+1,break_depth+1,return_type.clone())?);
            out.push_str("  }\n");i=end+1;continue;
        }
        if line=="BREAK"||line=="break"{
            if break_depth==0{return Err(format!("line {line_no}: BREAK is only valid inside a loop or SWITCH"));}
            out.push_str("  break;\n");i+=1;continue;
        }
        if line=="CONTINUE"||line=="continue"{
            if loop_depth==0{return Err(format!("line {line_no}: CONTINUE is only valid inside a loop"));}
            out.push_str("  continue;\n");i+=1;continue;
        }
        if line=="RETURN"||line=="RETURN;"||line=="return"||line=="return;"{
            let Some(ret)=return_type.as_deref() else{return Err(format!("line {line_no}: RETURN is only valid inside a function"));};
            if ret!="void"{return Err(format!("line {line_no}: function must return a value of sys.{ret}"));}
            out.push_str("  return;\n");i+=1;continue;
        }
        if line.starts_with("RETURN ")||line.starts_with("return "){
            let Some(ret)=return_type.as_deref() else{return Err(format!("line {line_no}: RETURN is only valid inside a function"));};
            if ret=="void"{return Err(format!("line {line_no}: void function cannot return a value"));}
            let source=line.split_once(' ').unwrap().1.trim().trim_end_matches(';');
            let value=parse_expression(source,types,*line_no)?;
            if !can_assign(ret,&value,source){return Err(format!("line {line_no}: return expects sys.{ret}, got sys.{}",value.ty));}
            out.push_str(&format!("  return {};\n",value.c));i+=1;continue;
        }
        if let Some(name)=line.strip_prefix("LABEL ").and_then(|x|x.strip_suffix(':')){
            out.push_str(&format!("man_label_{name}: ;\n"));i+=1;continue;
        }
        if let Some(name)=line.strip_prefix("GOTO "){
            out.push_str(&format!("  goto man_label_{};\n",name.trim().trim_end_matches(';')));i+=1;continue;
        }
        if line=="}" {return Err(format!("line {line_no}: closing brace without SCOPE"));}
        if line.is_empty(){i+=1;continue;}
        if declaration(line,*line_no)?.is_some() {
            let (ty,name,value,mov)=declaration(line,*line_no)?.unwrap();
            if let Some(struct_name)=ty.strip_prefix("struct:"){
                let value_c=compile_struct_initializer(struct_name,&value,types,*line_no)?;
                if global_init&&globals.contains(&name){out.push_str(&format!("  {name} = {value_c};\n"));}else{out.push_str(&format!("  {} = {value_c};\n",c_decl(&name,&ty)));}
                known.insert(name.clone());types.insert(name.clone(),ty);mutable.remove(&name);if mov{mutable.insert(name);}i+=1;continue;
            }
            if let Some(fields)=tuple_parts(&ty){
                let Some(body)=value.trim().strip_prefix('(').and_then(|x|x.strip_suffix(')')) else{return Err(format!("line {line_no}: tuple initializer must use (value, ...)"));};
                let values=split_values(body);
                if values.len()!=fields.len(){return Err(format!("line {line_no}: tuple initializer needs exactly {} values",fields.len()));}
                let mut initializers=Vec::new();
                for (item,field) in values.iter().zip(&fields){let expr=parse_expression(item,types,*line_no)?;if !can_assign(field,&expr,item){return Err(format!("line {line_no}: tuple field expects sys.{field}, got sys.{}",expr.ty));}initializers.push(expr.c);}
                if global_init&&globals.contains(&name){for (ix,val) in initializers.iter().enumerate(){out.push_str(&format!("  {name}._{ix} = {val};\n"));}}
                else{out.push_str(&format!("  {} = {{{}}};\n",c_decl(&name,&ty),initializers.join(", ")));}
                known.insert(name.clone());types.insert(name.clone(),ty);mutable.remove(&name);if mov{mutable.insert(name);}i+=1;continue;
            }
            if let Some((element,size))=array_parts(&ty){
                let Some(body)=value.trim().strip_prefix('[').and_then(|x|x.strip_suffix(']')) else{return Err(format!("line {line_no}: fixed array initializer must use [value, ...]"));};
                let values=split_values(body);
                if values.len()!=size{return Err(format!("line {line_no}: array sys.{element}[{size}] needs exactly {size} initializer values"));}
                let mut initializers=Vec::new();
                for item in values {let expr=parse_expression(&item,types,*line_no)?;if !can_assign(element,&expr,&item){return Err(format!("line {line_no}: array element expects sys.{element}, got sys.{}",expr.ty));}initializers.push(expr.c);}
                if global_init&&globals.contains(&name){for (ix,val) in initializers.iter().enumerate(){out.push_str(&format!("  {name}[{ix}] = {val};\n"));}}
                else{out.push_str(&format!("  {} = {{{}}};\n",c_decl(&name,&ty),initializers.join(", ")));}
                known.insert(name.clone());types.insert(name.clone(),ty);mutable.remove(&name);if mov{mutable.insert(name);}i+=1;continue;
            }
            let (c_value,inferred)=if ty=="obj"&&value=="()"{
                ("\"\"".to_string(),"obj".to_string())
            }else if (ty=="float"||ty=="f32"||ty=="f64")&&value.starts_with('"')&&value.ends_with('"'){
                let parsed=parse_expression(&value[1..value.len()-1],types,*line_no)?;
                (parsed.c,parsed.ty)
            }else{
                let parsed=parse_expression(&value,types,*line_no)?;
                (parsed.c,parsed.ty)
            };
            if !can_assign(&ty,&Typed{c:c_value.clone(),ty:inferred.clone()},&value){
                return Err(format!("line {line_no}: cannot assign {} expression to sys.{ty}",inferred));
            }
            if global_init&&globals.contains(&name) {
                out.push_str(&format!("  {name} = {c_value};\n"));
            } else {
                out.push_str(&format!("  {} {name} = {c_value};\n",c_type(&ty)));
            }
            known.insert(name.clone());types.insert(name.clone(),ty);mutable.remove(&name);if mov{mutable.insert(name);}i+=1;continue;
        }
        if line.starts_with("sys.out(")&&line.ends_with(')') {
            let arg=unwrap_op(line[8..line.len()-1].trim());
            let expr=parse_expression(arg,types,*line_no)?;
            if expr.ty=="str"||expr.ty=="obj" {out.push_str(&format!("  puts({});\n",expr.c));}
            else if expr.ty=="char" {out.push_str(&format!("  printf(\"%c\\n\", (int)({}));\n",expr.c));}
            else if expr.ty=="bool" {out.push_str(&format!("  puts(({}) ? \"true\" : \"false\");\n",expr.c));}
            else if expr.ty=="f32"||expr.ty=="f64"||expr.ty=="float" {out.push_str(&format!("  printf(\"%g\\n\", (double)({}));\n",expr.c));}
            else if expr.ty.starts_with('u') {out.push_str(&format!("  printf(\"%llu\\n\", (unsigned long long)({}));\n",expr.c));}
            else {out.push_str(&format!("  printf(\"%lld\\n\", (long long)({}));\n",expr.c));}
            i+=1;continue;
        }
        if line.starts_with("CALL FUN(")&&line.ends_with(')') {
            let call=line[9..line.len()-1].trim();
            let (name,args)=if let Some(open)=call.find('(') {
                if !call.ends_with(')'){return Err(format!("line {line_no}: malformed function call"));}
                (call[..open].trim(),call[open+1..call.len()-1].split(',').map(str::trim).filter(|s|!s.is_empty()).map(str::to_string).collect::<Vec<_>>())
            } else {(call,Vec::new())};
            let Some(fun)=functions.get(name) else{return Err(format!("line {line_no}: unknown function '{name}'"));};
            let args=if args.is_empty()&&!fun.params.is_empty(){fun.params.iter().map(|(p,_)|if known.contains(p){p.clone()}else{String::new()}).collect()}else{args};
            if args.len()!=fun.params.len()||args.iter().any(String::is_empty){return Err(format!("line {line_no}: function '{name}' expects {} argument(s); pass them in CALL FUN({name}(...))",fun.params.len()));}
            for ((param,expected),arg) in fun.params.iter().zip(&args){
                let actual=parse_expression(arg,types,*line_no)?;
                if !can_assign(expected,&actual,arg){return Err(format!("line {line_no}: argument for {param} expects sys.{expected}, got sys.{}",actual.ty));}
            }
            out.push_str(&format!("  man_fn_{name}({});\n",args.join(", ")));i+=1;continue;
        }
        if let Some((lhs,value))=line.split_once('=') {
            let lhs=lhs.trim();let value=value.trim();
            if let Some((base,_field))=lhs.split_once('.') {
                if known.contains(base){
                    if !mutable.contains(base){return Err(format!("line {line_no}: cannot mutate field of immutable value '{base}'"));}
                    let target=parse_expression(lhs,types,*line_no)?;let expr=parse_expression(unwrap_op(value),types,*line_no)?;
                    if !can_assign(&target.ty,&expr,value){return Err(format!("line {line_no}: cannot assign sys.{} to field of type sys.{}",expr.ty,target.ty));}
                    out.push_str(&format!("  {} = {};\n",target.c,expr.c));i+=1;continue;
                }
            }
            if lhs.contains('[')&&lhs.ends_with(']'){
                let Some(open)=lhs.find('[')else{unreachable!()};let base=lhs[..open].trim();
                if !known.contains(base){return Err(format!("line {line_no}: unknown variable '{base}'"));}
                if !mutable.contains(base){return Err(format!("line {line_no}: cannot mutate immutable array '{base}'; declare it with 'let MOV'"));}
                let target=parse_expression(lhs,types,*line_no)?;let expr=parse_expression(unwrap_op(value),types,*line_no)?;
                if !can_assign(&target.ty,&expr,value){return Err(format!("line {line_no}: cannot assign sys.{} to array element sys.{}",expr.ty,target.ty));}
                out.push_str(&format!("  {} = {};\n",target.c,expr.c));i+=1;continue;
            }
            let name=lhs;
            if !known.contains(name){return Err(format!("line {line_no}: unknown variable '{name}'"));}
            if !mutable.contains(name){return Err(format!("line {line_no}: cannot mutate immutable variable '{name}'; declare it with 'let MOV'"));}
            if value.starts_with("sys.in(")&&value.ends_with(')') {
                let prompt=&value[7..value.len()-1];
                if !types.get(name).is_some_and(|t|t=="obj"||t=="str"){return Err(format!("line {line_no}: sys.in() requires a sys.obj or sys.str variable"));}
                out.push_str(&format!("  printf(\"%s\", {}); char man_input_{name}[4096]; if (!fgets(man_input_{name}, sizeof man_input_{name}, stdin)) man_input_{name}[0] = 0; man_input_{name}[strcspn(man_input_{name}, \"\\n\")] = 0; {name} = man_input_{name};\n",unwrap_op(prompt)));i+=1;continue;
            }
            let source=unwrap_op(value);
            let expr=parse_expression(source,types,*line_no)?;
            let target=types.get(name).map(String::as_str).unwrap_or("int");
            if !can_assign(target,&expr,source){return Err(format!("line {line_no}: cannot assign {} expression to sys.{target}",expr.ty));}
            out.push_str(&format!("  {name} = {};\n",expr.c));i+=1;continue;
        }
        if line.starts_with("sys.op("){i+=1;continue;}
        if line.starts_with("EXPORT "){i+=1;continue;}
        return Err(format!("line {line_no}: unsupported statement"));
    }
    Ok(out)
}

fn translate(src:&str)->Result<String,String>{
    let mut main_lines=Vec::new();let mut functions=std::collections::HashMap::<String,Function>::new();
    let mut structs=std::collections::HashMap::<String,Vec<(String,String)>>::new();
    let mut src_lines:Vec<(usize,String)>=Vec::new();
    for (idx,raw) in src.lines().enumerate(){
        let line=raw.split("##").next().unwrap_or("").trim();
        if let Some(tail)=line.strip_prefix("} ELSE IF "){
            src_lines.push((idx+1,"}".into()));src_lines.push((idx+1,format!("ELSE IF {tail}")));
        }else if let Some(tail)=line.strip_prefix("} ELSE "){
            src_lines.push((idx+1,"}".into()));src_lines.push((idx+1,format!("ELSE {tail}")));
        }else if let Some(tail)=line.strip_prefix("} WHILE "){
            src_lines.push((idx+1,"}".into()));src_lines.push((idx+1,format!("WHILE {tail}")));
        }else{src_lines.push((idx+1,line.to_string()));}
    }
    let mut i=0;
    while i<src_lines.len(){
        let (line_no,line)=&src_lines[i];
        if line.starts_with("STRUCT ")&&line.ends_with('{') {
            let name=line[7..line.len()-1].trim();
            if !valid_ident(name)||structs.contains_key(name){return Err(format!("line {line_no}: invalid or duplicate struct name '{name}'"));}
            let mut fields=Vec::new();i+=1;
            while i<src_lines.len()&&src_lines[i].1!="}"{
                let (field_line,field_src)=&src_lines[i];
                if !field_src.is_empty(){let Some((field,raw_ty))=field_src.split_once(':') else{return Err(format!("line {field_line}: struct field syntax is name: sys.TYPE"));};let field=field.trim();let field_ty=raw_ty.trim().strip_prefix("sys.").unwrap_or(raw_ty.trim());if !valid_ident(field)||(!supported_type(field_ty)&&!valid_ident(field_ty)){return Err(format!("line {field_line}: invalid struct field or type"));}if fields.iter().any(|(n,_)|n==field){return Err(format!("line {field_line}: duplicate struct field '{field}'"));}fields.push((field.to_string(),field_ty.to_string()));}
                i+=1;
            }
            if i>=src_lines.len(){return Err(format!("line {line_no}: unterminated struct '{name}'"));}
            if fields.is_empty(){return Err(format!("line {line_no}: struct '{name}' must contain at least one field"));}
            structs.insert(name.to_string(),fields);i+=1;continue;
        }
        if line.starts_with("FUN ") {
            let arrow=line.find("->").ok_or_else(||format!("line {line_no}: expected -> in function declaration"))?;
            let sig=line[4..arrow].trim();let open=sig.find('(').ok_or_else(||format!("line {line_no}: expected function parameters"))?;
            if !sig.ends_with(')'){return Err(format!("line {line_no}: malformed function declaration"));}
            let name=sig[..open].trim();if !valid_ident(name){return Err(format!("line {line_no}: invalid function name '{name}'"));}
            let params=sig[open+1..sig.len()-1].split(',').map(str::trim).filter(|s|!s.is_empty()).map(|part|{
                if let Some((n,t))=part.split_once(':'){(n.trim().to_string(),t.trim().strip_prefix("sys.").unwrap_or(t.trim()).to_string())}else{(part.to_string(),"i64".to_string())}
            }).collect::<Vec<_>>();
            if params.iter().any(|(p,t)|!valid_ident(p)||!supported_type(t)){return Err(format!("line {line_no}: invalid function parameter or type"));}
            if params.iter().map(|(p,_)|p).collect::<std::collections::HashSet<_>>().len()!=params.len(){return Err(format!("line {line_no}: duplicate function parameter"));}
            if functions.contains_key(name){return Err(format!("line {line_no}: duplicate function '{name}'"));}
            let after=&line[arrow+2..];let brace=after.find('{').ok_or_else(||format!("line {line_no}: expected '{{' after ->"))?;
            let ret=after[..brace].trim();let ret=if ret.is_empty(){"void"}else{ret.strip_prefix("sys.").unwrap_or(ret)};
            if ret!="void"&&!supported_type(ret){return Err(format!("line {line_no}: unsupported return type sys.{ret}"));}
            let mut body=Vec::new();let first=after[brace+1..].trim();let mut depth=1usize;
            if let Some(close)=first.find('}') {let statement=first[..close].trim();if !statement.is_empty(){body.push((*line_no,statement.to_string()));}depth=0;}
            else if !first.is_empty(){body.push((*line_no,first.to_string()));}
            i+=1;
            while depth>0&&i<src_lines.len(){
                let (n,s)=&src_lines[i];
                if block_open(s){depth+=1;body.push((*n,s.clone()));}
                else if s=="}"{depth-=1;if depth>0{body.push((*n,s.clone()));}}
                else if !s.is_empty(){body.push((*n,s.clone()));}
                i+=1;
            }
            if depth>0{return Err(format!("line {line_no}: unterminated function body"));}
            functions.insert(name.to_string(),Function{params,ret:ret.to_string(),lines:body});continue;
        }
        if !line.is_empty()&&!line.starts_with("EXPORT "){main_lines.push((*line_no,line.clone()));}i+=1;
    }
    validate_labels(&main_lines)?;
    for function in functions.values(){validate_labels(&function.lines)?;}
    for (name,fields) in &structs{for (_,ty) in fields{if !supported_type(ty)&&!structs.contains_key(ty){return Err(format!("unknown type '{ty}' in struct '{name}'"));}}}
    let mut struct_order=Vec::new();let mut marks=std::collections::HashMap::new();
    for name in structs.keys(){visit_struct(name,&structs,&mut marks,&mut struct_order)?;}
    let mut struct_types=Types::new();
    for (name,fields) in &structs{struct_types.insert(format!("@struct:{name}"),fields.iter().map(|(f,t)|format!("{f}:{}",if structs.contains_key(t){format!("struct:{t}")}else{t.clone()})).collect::<Vec<_>>().join(","));}
    let mut global_types=Types::new();let mut globals=Names::new();let mut global_mut=Names::new();
    let mut scope_depth=0usize;
    for (n,line) in &main_lines {
        if block_open(line){scope_depth+=1;continue;}
        if line=="}"{scope_depth=scope_depth.saturating_sub(1);continue;}
        if scope_depth==0 {if let Some((ty,name,_,mov))=declaration(line,*n)?{global_types.insert(name.clone(),ty);globals.insert(name.clone());if mov{global_mut.insert(name);}}}
    }
    let mut global_code=String::new();
    for name in &struct_order{
        let fields=&structs[name];
        global_code.push_str(&format!("struct Man_{name} {{\n"));
        for (field,ty) in fields{let field_type=if structs.contains_key(ty){format!("struct:{ty}")}else{ty.clone()};global_code.push_str(&format!("  {};\n",c_decl(field,&field_type)));}
        global_code.push_str("};\n");
    }
    for (n,line) in &main_lines {
        if block_open(line) {scope_depth+=1;continue;}
        if line=="}" {scope_depth=scope_depth.saturating_sub(1);continue;}
        if scope_depth==0 {if let Some((ty,name,_,_))=declaration(line,*n)?{global_code.push_str(&format!("{};\n",c_decl(&name,&ty)));}}
    }
    let mut compile_types=global_types.clone();
    compile_types.extend(struct_types.clone());
    for (name,fun) in &functions { compile_types.insert(format!("@fn:{name}"),format!("{}|{}",fun.ret,fun.params.iter().map(|(_,t)|t.clone()).collect::<Vec<_>>().join(","))); }
    let main_body=compile_lines(&main_lines,&mut compile_types.clone(),&mut globals.clone(),&mut global_mut.clone(),&globals,&functions,true,0,0,None)?;
    let mut defs=String::new();
    for (name,fun) in &functions {
        let params=fun.params.iter().map(|(p,t)|format!("{} {p}",c_type(t))).collect::<Vec<_>>().join(", ");
        defs.push_str(&format!("static {} man_fn_{name}({});\n",c_type(&fun.ret),if params.is_empty(){"void".into()}else{params}));
    }
    for (name,fun) in &functions {
        let params=fun.params.iter().map(|(p,t)|format!("{} {p}",c_type(t))).collect::<Vec<_>>().join(", ");
        let mut types=compile_types.clone();let mut known=globals.clone();let mut mutable=global_mut.clone();
        for (p,t) in &fun.params{types.insert(p.clone(),t.clone());known.insert(p.clone());mutable.remove(p);}
        let code=compile_lines(&fun.lines,&mut types,&mut known,&mut mutable,&globals,&functions,false,0,0,Some(fun.ret.clone()))?;
        defs.push_str(&format!("static {} man_fn_{name}({}) {{\n{code}}}\n",c_type(&fun.ret),if params.is_empty(){"void".into()}else{params}));
    }
    let uses_arrays=main_lines.iter().chain(functions.values().flat_map(|f|f.lines.iter())).any(|(n,line)|declaration(line,*n).ok().flatten().is_some_and(|(ty,_,_,_)|array_parts(&ty).is_some()));
    let array_helper=if uses_arrays{"static size_t man_index(long long i, size_t n) { if (i < 0 || (unsigned long long)i >= n) { fputs(\"array index out of bounds\\n\", stderr); exit(1); } return (size_t)i; }\n\n"}else{""};
    Ok(format!("#include <stdio.h>\n#include <string.h>\n#include <stdint.h>\n#include <stdbool.h>\n#include <stdlib.h>\n\n{array_helper}{global_code}\n{defs}\nint main(void) {{\n{main_body}  return 0;\n}}\n"))
}

fn unwrap_op(s:&str)->&str {
    let s=s.trim();
    if s.starts_with("sys.op(")&&s.ends_with(')') { s[7..s.len()-1].trim() } else { s }
}

fn valid_ident(s:&str)->bool { let mut c=s.chars(); matches!(c.next(),Some(x) if x.is_ascii_alphabetic()||x=='_') && c.all(|x|x.is_ascii_alphanumeric()||x=='_') }

fn compile(file:&Path, execute:bool)->Result<(),String>{
    let source=fs::read_to_string(file).map_err(|e|format!("{}: {e}",file.display()))?;
    let c=translate(&source).map_err(|e|format!("{}: {e}",file.display()))?;
    let dir=PathBuf::from("target");fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    let name=file.file_stem().unwrap_or_default().to_string_lossy();
    let cfile=dir.join(format!("{name}.c"));let exe=dir.join(name.as_ref());
    fs::write(&cfile,c).map_err(|e|e.to_string())?;
    let status=Command::new("cc").args(["-std=c11","-Wall","-Wextra","-o"]).arg(&exe).arg(&cfile).status().map_err(|e|format!("could not start cc: {e}"))?;
    if !status.success(){return Err("C compiler reported an error".into());}
    if execute { let status=Command::new(exe).status().map_err(|e|e.to_string())?;if !status.success(){return Err(format!("program exited with {status}"));} }
    Ok(())
}

fn main()->ExitCode{
    let mut args=env::args().skip(1);let command=args.next().unwrap_or_default();
    if command=="--version"||command=="-V"{println!("ManBase 0.1.0");return ExitCode::SUCCESS;}
    if command=="help"||command=="--help"||command=="-h"||command.is_empty(){println!("ManBase — Rust compiler and C transpiler\n\nUsage:\n  man run <file.man>\n  man build <file.man>\n  man transpile <file.man> [-o output.c]");return ExitCode::SUCCESS;}
    let Some(path)=args.next() else {eprintln!("man: expected a source file");return ExitCode::from(2)};
    let file=Path::new(&path);
    let result=match command.as_str(){
        "run"=>compile(file,true),
        "build"=>compile(file,false),
        "transpile"=>{let out=args.next().filter(|x|x=="-o").and_then(|_|args.next()).unwrap_or_else(||format!("{}.c",file.display()));fs::read_to_string(file).map_err(|e|e.to_string()).and_then(|s|translate(&s)).and_then(|s|fs::write(out,s).map_err(|e|e.to_string()))},
        _=>Err(format!("unknown command '{command}'"))
    };
    match result{Ok(())=>ExitCode::SUCCESS,Err(e)=>{eprintln!("man: {e}");ExitCode::FAILURE}}
}
