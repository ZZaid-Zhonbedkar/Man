mod expression;
use expression::{can_assign, parse as parse_expression, Typed};
use std::{env, fs, path::{Path, PathBuf}, process::{Command, ExitCode}};

type Types = std::collections::HashMap<String, String>;
type Names = std::collections::HashSet<String>;

struct Function { params: Vec<String>, lines: Vec<(usize, String)> }

fn declaration(line: &str, line_no: usize) -> Result<Option<(String, String, String, bool)>, String> {
    let (rest,mov)=if let Some(r)=line.strip_prefix("let "){
        if let Some(r)=r.strip_prefix("MOV "){(r,true)}else{(r,false)}
    } else if let Some(r)=line.strip_prefix("const "){(r,false)}
    else if let Some(r)=line.strip_prefix("final "){(r,false)}
    else{return Ok(None)};
    let Some(rest)=rest.strip_prefix("sys.") else{return Err(format!("line {line_no}: expected a sys.TYPE declaration"));};
    let (ty,rest)=rest.split_once(' ').ok_or_else(||format!("line {line_no}: expected a variable name"))?;
    let (name,value)=rest.split_once('=').ok_or_else(||format!("line {line_no}: expected '=' and an initial value"))?;
    let name=name.trim(); let value=unwrap_op(value.trim());
    if !valid_ident(name){return Err(format!("line {line_no}: invalid variable name '{name}'"));}
            validate_integer_literal(ty,value,line_no)?;
    if !matches!(ty,"int"|"float"|"str"|"bool"|"obj"|"i8"|"u8"|"i16"|"u16"|"i32"|"u32"|"i64"|"u64"|"f32"|"f64"|"char"){return Err(format!("line {line_no}: unsupported type sys.{ty}"));}
    Ok(Some((ty.to_string(),name.to_string(),value.to_string(),mov)))
}

fn c_type(ty:&str)->&'static str{
    match ty{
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

fn compile_lines(lines:&[(usize,String)], types:&mut Types, known:&mut Names, mutable:&mut Names, globals:&Names, functions:&std::collections::HashMap<String,Function>, global_init:bool)->Result<String,String>{
    let mut out=String::new();
    let mut i=0;
    while i<lines.len() {
        let (line_no,line)=&lines[i];
        if line=="SCOPE {" {
            let mut depth=1usize;let mut end=i+1;
            while end<lines.len(){if lines[end].1=="SCOPE {"{depth+=1;}else if lines[end].1=="}"{depth-=1;if depth==0{break;}}end+=1;}
            if depth!=0{return Err(format!("line {line_no}: unterminated SCOPE block"));}
            let nested=&lines[i+1..end];
            let mut nested_types=types.clone();let mut nested_known=known.clone();let mut nested_mutable=mutable.clone();
            out.push_str("  {\n");
            out.push_str(&compile_lines(nested,&mut nested_types,&mut nested_known,&mut nested_mutable,globals,functions,false)?);
            out.push_str("  }\n");i=end+1;continue;
        }
        if line=="}" {return Err(format!("line {line_no}: closing brace without SCOPE"));}
        if line.is_empty(){i+=1;continue;}
        if declaration(line,*line_no)?.is_some() {
            let (ty,name,value,mov)=declaration(line,*line_no)?.unwrap();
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
            let args=if args.is_empty()&&!fun.params.is_empty(){fun.params.iter().map(|p|if known.contains(p){p.clone()}else{String::new()}).collect()}else{args};
            if args.len()!=fun.params.len()||args.iter().any(String::is_empty){return Err(format!("line {line_no}: function '{name}' expects {} argument(s); pass them in CALL FUN({name}(...))",fun.params.len()));}
            for (param,arg) in fun.params.iter().zip(&args){
                let actual=parse_expression(arg,types,*line_no)?;
                let expected=types.get(param).map(String::as_str).unwrap_or("int");
                if !can_assign(expected,&actual,arg){return Err(format!("line {line_no}: argument for {param} expects sys.{expected}, got sys.{}",actual.ty));}
            }
            out.push_str(&format!("  man_fn_{name}({});\n",args.join(", ")));i+=1;continue;
        }
        if let Some((name,value))=line.split_once('=') {
            let name=name.trim();let value=value.trim();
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
    let src_lines:Vec<(usize,String)>=src.lines().enumerate().map(|(i,s)|(i+1,s.split("##").next().unwrap_or("").trim().to_string())).collect();
    let mut i=0;
    while i<src_lines.len(){
        let (line_no,line)=&src_lines[i];
        if line.starts_with("FUN ") {
            let arrow=line.find("->").ok_or_else(||format!("line {line_no}: expected -> in function declaration"))?;
            let sig=line[4..arrow].trim();let open=sig.find('(').ok_or_else(||format!("line {line_no}: expected function parameters"))?;
            if !sig.ends_with(')'){return Err(format!("line {line_no}: malformed function declaration"));}
            let name=sig[..open].trim();if !valid_ident(name){return Err(format!("line {line_no}: invalid function name '{name}'"));}
            let params=sig[open+1..sig.len()-1].split(',').map(str::trim).filter(|s|!s.is_empty()).map(str::to_string).collect::<Vec<_>>();
            if params.iter().any(|p|!valid_ident(p)){return Err(format!("line {line_no}: invalid function parameter"));}
            if functions.contains_key(name){return Err(format!("line {line_no}: duplicate function '{name}'"));}
            let after=&line[arrow+2..];let brace=after.find('{').ok_or_else(||format!("line {line_no}: expected '{{' after ->"))?;
            let mut body=Vec::new();let first=after[brace+1..].trim();let mut depth=1usize;
            if let Some(close)=first.find('}') {let statement=first[..close].trim();if !statement.is_empty(){body.push((*line_no,statement.to_string()));}depth=0;}
            else if !first.is_empty(){body.push((*line_no,first.to_string()));}
            i+=1;
            while depth>0&&i<src_lines.len(){
                let (n,s)=&src_lines[i];
                if s=="SCOPE {"{depth+=1;body.push((*n,s.clone()));}
                else if s=="}"{depth-=1;if depth>0{body.push((*n,s.clone()));}}
                else if !s.is_empty(){body.push((*n,s.clone()));}
                i+=1;
            }
            if depth>0{return Err(format!("line {line_no}: unterminated function body"));}
            functions.insert(name.to_string(),Function{params,lines:body});continue;
        }
        if !line.is_empty()&&!line.starts_with("EXPORT "){main_lines.push((*line_no,line.clone()));}i+=1;
    }
    let mut global_types=Types::new();let mut globals=Names::new();let mut global_mut=Names::new();
    let mut scope_depth=0usize;
    for (n,line) in &main_lines {
        if line=="SCOPE {"{scope_depth+=1;continue;}
        if line=="}"{scope_depth=scope_depth.saturating_sub(1);continue;}
        if scope_depth==0 {if let Some((ty,name,_,mov))=declaration(line,*n)?{global_types.insert(name.clone(),ty);globals.insert(name.clone());if mov{global_mut.insert(name);}}}
    }
    let mut global_code=String::new();
    for (n,line) in &main_lines {
        if line=="SCOPE {" {scope_depth+=1;continue;}
        if line=="}" {scope_depth=scope_depth.saturating_sub(1);continue;}
        if scope_depth==0 {if let Some((ty,name,_,_))=declaration(line,*n)?{global_code.push_str(&format!("{} {name};\n",c_type(&ty)));}}
    }
    let main_body=compile_lines(&main_lines,&mut global_types.clone(),&mut globals.clone(),&mut global_mut.clone(),&globals,&functions,true)?;
    let mut defs=String::new();
    for (name,fun) in &functions {
        let params=fun.params.iter().map(|p|format!("{} {p}",global_types.get(p).map(|t|c_type(t)).unwrap_or("long long"))).collect::<Vec<_>>().join(", ");
        defs.push_str(&format!("static void man_fn_{name}({});\n",if params.is_empty(){"void".into()}else{params}));
    }
    for (name,fun) in &functions {
        let params=fun.params.iter().map(|p|format!("{} {p}",global_types.get(p).map(|t|c_type(t)).unwrap_or("long long"))).collect::<Vec<_>>().join(", ");
        let mut types=global_types.clone();let mut known=globals.clone();let mut mutable=global_mut.clone();
        for p in &fun.params{types.entry(p.clone()).or_insert_with(||"int".into());known.insert(p.clone());mutable.remove(p);}
        let code=compile_lines(&fun.lines,&mut types,&mut known,&mut mutable,&globals,&functions,false)?;
        defs.push_str(&format!("static void man_fn_{name}({}) {{\n{code}}}\n",if params.is_empty(){"void".into()}else{params}));
    }
    Ok(format!("#include <stdio.h>\n#include <string.h>\n#include <stdint.h>\n#include <stdbool.h>\n\n{global_code}\n{defs}\nint main(void) {{\n{main_body}  return 0;\n}}\n"))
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
