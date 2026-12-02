use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Typed { pub c: String, pub ty: String }

#[derive(Clone, Debug, PartialEq)]
enum Token { Number(String), Name(String), Text(String), Character(String), Op(String), Left, Right, LeftBracket, RightBracket, Dot, Comma, End }

struct Lexer { chars: Vec<char>, at: usize }

impl Lexer {
    fn new(src: &str) -> Self { Self { chars: src.chars().collect(), at: 0 } }
    fn tokens(mut self) -> Result<Vec<Token>, String> {
        let mut out=Vec::new();
        while self.at<self.chars.len() {
            let c=self.chars[self.at];
            if c.is_whitespace(){self.at+=1;continue;}
            if c=='r'&&self.chars.get(self.at+1)==Some(&'"'){
                let start=self.at;self.at+=2;self.string_body('"')?;out.push(Token::Text(self.chars[start..self.at].iter().collect()));continue;
            }
            if c=='"' {let start=self.at;self.at+=1;self.string_body('"')?;out.push(Token::Text(self.chars[start..self.at].iter().collect()));continue;}
            if c=='\'' {let start=self.at;self.at+=1;self.string_body('\'')?;out.push(Token::Character(self.chars[start..self.at].iter().collect()));continue;}
            if c.is_ascii_digit(){
                let start=self.at;self.at+=1;
                while self.at<self.chars.len()&&(self.chars[self.at].is_ascii_digit()||self.chars[self.at]=='_'||self.chars[self.at]=='.'||self.chars[self.at]=='e'||self.chars[self.at]=='E'||((self.chars[self.at]=='+'||self.chars[self.at]=='-')&&matches!(self.chars.get(self.at.wrapping_sub(1)),Some('e'|'E')))){self.at+=1;}
                out.push(Token::Number(self.chars[start..self.at].iter().collect()));continue;
            }
            if c.is_ascii_alphabetic()||c=='_' {let start=self.at;self.at+=1;while self.at<self.chars.len()&&(self.chars[self.at].is_ascii_alphanumeric()||self.chars[self.at]=='_'){self.at+=1;}out.push(Token::Name(self.chars[start..self.at].iter().collect()));continue;}
            if c=='(' {out.push(Token::Left);self.at+=1;continue;}
            if c==')' {out.push(Token::Right);self.at+=1;continue;}
            if c=='[' {out.push(Token::LeftBracket);self.at+=1;continue;}
            if c==']' {out.push(Token::RightBracket);self.at+=1;continue;}
            if c=='.' {out.push(Token::Dot);self.at+=1;continue;}
            if c==',' {out.push(Token::Comma);self.at+=1;continue;}
            let two=if self.at+1<self.chars.len(){self.chars[self.at..self.at+2].iter().collect::<String>()}else{String::new()};
            if ["&&","||","==","!=","<=",">=","<<",">>"].contains(&two.as_str()){out.push(Token::Op(two));self.at+=2;continue;}
            if "+-*/%<>&|^!~".contains(c){out.push(Token::Op(c.to_string()));self.at+=1;continue;}
            return Err(format!("unexpected character {c:?} in expression"));
        }
        out.push(Token::End);Ok(out)
    }
    fn string_body(&mut self, quote:char)->Result<(),String>{
        let mut escaped=false;
        while self.at<self.chars.len(){let c=self.chars[self.at];self.at+=1;if escaped{escaped=false;continue;}if c=='\\'{escaped=true;continue;}if c==quote{return Ok(());}}
        Err("unterminated literal in expression".into())
    }
}

struct Parser<'a>{tokens:Vec<Token>,at:usize,types:&'a HashMap<String,String>}
impl<'a> Parser<'a>{
    fn peek(&self)->&Token{&self.tokens[self.at]}
    fn take(&mut self)->Token{let t=self.tokens[self.at].clone();self.at+=1;t}
    fn expression(&mut self,min:u8)->Result<Typed,String>{
        let mut lhs=match self.take(){
            Token::Number(n)=>{let ty=if n.contains('.')||n.contains('e')||n.contains('E'){"f64"}else{"i64"};Typed{c:n.replace('_',""),ty:ty.into()}},
            Token::Text(s)=>Typed{c:encode_string(&s)?,ty:"str".into()},
            Token::Character(s)=>Typed{c:encode_char(&s)?,ty:"char".into()},
            Token::Name(n) if n=="true"=>Typed{c:"1".into(),ty:"bool".into()},
            Token::Name(n) if n=="false"=>Typed{c:"0".into(),ty:"bool".into()},
            Token::Name(n)=>{
                if self.peek()==&Token::Left {
                    self.take();
                    let meta=self.types.get(&format!("@fn:{n}")).ok_or_else(||format!("unknown function '{n}' in expression"))?.clone();
                    let (ret,params)=meta.split_once('|').unwrap_or(("void",""));
                    let expected=if params.is_empty(){Vec::new()}else{params.split(',').collect::<Vec<_>>()};
                    let mut args=Vec::new();
                    if self.peek()!=&Token::Right { loop { args.push(self.expression(0)?); if self.peek()==&Token::Comma {self.take();continue;} break; } }
                    if self.take()!=Token::Right{return Err(format!("expected ')' after arguments to {n}"));}
                    if args.len()!=expected.len(){return Err(format!("function '{n}' expects {} argument(s), got {}",expected.len(),args.len()));}
                    for (arg,want) in args.iter().zip(expected) { if canonical(&arg.ty)!=canonical(want) {return Err(format!("argument to {n} expects sys.{want}, got sys.{}",arg.ty));} }
                    if ret=="void"{return Err(format!("void function '{n}' cannot be used as a value"));}
                    Typed{c:format!("man_fn_{n}({})",args.iter().map(|a|a.c.as_str()).collect::<Vec<_>>().join(", ")),ty:ret.into()}
                } else {
                    let Some(ty)=self.types.get(&n) else{return Err(format!("unknown variable '{n}' in expression"));};
                    if self.peek()==&Token::LeftBracket {
                        self.take();let index=self.expression(0)?;
                        if !is_integer(&index.ty){return Err("array index must have an integer type".into());}
                        if self.take()!=Token::RightBracket{return Err("expected ']' after array index".into());}
                        let mut parts=ty.split(':');
                        if parts.next()!=Some("array"){return Err(format!("'{n}' is not an array"));}
                        let element=parts.next().unwrap_or("int");let length=parts.next().unwrap_or("0");
                        Typed{c:format!("{n}[man_index((long long)({}), {length})]",index.c),ty:element.into()}
                    }else{Typed{c:n,ty:ty.clone()}}
                }
            },
            Token::Left=>{let e=self.expression(0)?;if self.take()!=Token::Right{return Err("expected ')' in expression".into());}Typed{c:format!("({})",e.c),ty:e.ty}},
            Token::Op(op) if op=="-"||op=="+"||op=="!"||op=="~"=>{
                let e=self.expression(11)?;
                if op=="!"&&!is_bool(&e.ty){return Err("logical ! requires a bool operand".into());}
                if op=="~"&&!is_integer(&e.ty){return Err("bitwise ~ requires an integer operand".into());}
                if (op=="-"||op=="+")&&!is_numeric(&e.ty){return Err(format!("unary {op} requires a numeric operand"));}
                Typed{c:format!("({op}{})",e.c),ty:e.ty}
            },
            t=>return Err(format!("expected a value in expression, found {t:?}"))
        };
        loop {
            if self.peek()!=&Token::Dot { break; }
            self.take();
            match self.take(){
                Token::Number(field)=>{
                    let ix=field.parse::<usize>().map_err(|_|"invalid tuple field position")?;
                    let fields=lhs.ty.strip_prefix("tuple:").ok_or_else(||format!("type sys.{} has no positional fields",lhs.ty))?.split(':').collect::<Vec<_>>();
                    let field_ty=*fields.get(ix).ok_or_else(||format!("tuple field {ix} is out of range"))?;
                    lhs=Typed{c:format!("{}._{ix}",lhs.c),ty:field_ty.into()};
                },
                Token::Name(field)=>{
                    let struct_name=lhs.ty.strip_prefix("struct:").ok_or_else(||format!("type sys.{} has no named fields",lhs.ty))?;
                    let meta=self.types.get(&format!("@struct:{struct_name}")).ok_or_else(||format!("unknown struct type '{struct_name}'"))?;
                    let fields=meta.split(',').filter_map(|part|part.split_once(':')).collect::<Vec<_>>();
                    let (_,field_ty)=fields.iter().find(|(f,_)|*f==field).ok_or_else(||format!("struct '{struct_name}' has no field '{field}'"))?;
                    lhs=Typed{c:format!("{}.{field}",lhs.c),ty:(*field_ty).into()};
                },
                _=>return Err("expected tuple index or struct field after '.'".into())
            }
        }
        loop{
            let Token::Op(op)=self.peek() else{break;};let Some(p)=precedence(op)else{break;};if p<min{break;}
            let op=op.clone();self.take();let rhs=self.expression(p+1)?;
            lhs=combine(lhs,rhs,&op)?;
        }
        Ok(lhs)
    }
}

fn precedence(op:&str)->Option<u8>{Some(match op{"||"=>1,"&&"=>2,"|"=>3,"^"=>4,"&"=>5,"=="|"!="=>6,"<"|"<="|">"|">="=>7,"<<"|">>"=>8,"+"|"-"=>9,"*"|"/"|"%"=>10,_=>return None})}
fn canonical(t:&str)->&str{match t{"int"=>"i64","float"=>"f64",_=>t}}
fn is_bool(t:&str)->bool{canonical(t)=="bool"}
fn is_float(t:&str)->bool{matches!(canonical(t),"f32"|"f64")}
fn is_integer(t:&str)->bool{matches!(canonical(t),"i8"|"i16"|"i32"|"i64"|"u8"|"u16"|"u32"|"u64"|"char")}
fn is_numeric(t:&str)->bool{is_float(t)||is_integer(t)}
fn width(t:&str)->u8{match canonical(t){"i8"|"u8"=>8,"i16"|"u16"=>16,"i32"|"u32"|"f32"=>32,"i64"|"u64"|"int"=>64,_=>64}}
fn unsigned(t:&str)->bool{canonical(t).starts_with('u')}
fn integer_common(a:&str,b:&str)->String{let w=width(a).max(width(b)).max(32);let u=unsigned(a)||unsigned(b);format!("{}{}",if u{"u"}else{"i"},w)}
fn numeric_common(a:&str,b:&str)->String{
    if is_float(a)||is_float(b){if canonical(a)=="f64"||canonical(b)=="f64"||(!is_float(a)&&width(a)>=64)||(!is_float(b)&&width(b)>=64){"f64".into()}else{"f32".into()}}
    else{integer_common(a,b)}
}
fn combine(a:Typed,b:Typed,op:&str)->Result<Typed,String>{
    if matches!(op,"&&"|"||"){
        if a.ty!="bool"||b.ty!="bool"{return Err(format!("operator {op} requires bool operands"));}
        return Ok(Typed{c:format!("({} {op} {})",a.c,b.c),ty:"bool".into()});
    }
    if matches!(op,"=="|"!="|"<"|"<="|">"|">="){
        if !(is_numeric(&a.ty)&&is_numeric(&b.ty))&&canonical(&a.ty)!=canonical(&b.ty){return Err(format!("operator {op} cannot compare {} with {}",a.ty,b.ty));}
        return Ok(Typed{c:format!("({} {op} {})",a.c,b.c),ty:"bool".into()});
    }
    if matches!(op,"&"|"|"|"^"|"<<"|">>"){
        if !is_integer(&a.ty)||!is_integer(&b.ty){return Err(format!("operator {op} requires integer operands"));}
        return Ok(Typed{c:format!("({} {op} {})",a.c,b.c),ty:if op=="<<"||op==">>"{a.ty}else{integer_common(&a.ty,&b.ty)}});
    }
    if !is_numeric(&a.ty)||!is_numeric(&b.ty){return Err(format!("operator {op} requires numeric operands"));}
    if op=="%"&&(is_float(&a.ty)||is_float(&b.ty)){return Err("remainder operator % requires integer operands".into());}
    let ty=if op=="/"{"f64".into()}else{numeric_common(&a.ty,&b.ty)};
    let c=if op=="/"{format!("((double)({}) / (double)({}))",a.c,b.c)}else{format!("({} {op} {})",a.c,b.c)};
    Ok(Typed{c,ty})
}

pub fn parse(src:&str,types:&HashMap<String,String>,line:usize)->Result<Typed,String>{
    let src=src.trim();
    if let Some(inner)=src.strip_prefix("sys.cast(").and_then(|s|s.strip_suffix(')')){
        let Some(comma)=top_comma(inner)else{return Err(format!("line {line}: sys.cast expects a target type and an expression"));};
        let target=inner[..comma].trim().strip_prefix("sys.").ok_or_else(||format!("line {line}: cast target must use a sys.TYPE name"))?;
        if !matches!(target,"int"|"float"|"i8"|"u8"|"i16"|"u16"|"i32"|"u32"|"i64"|"u64"|"f32"|"f64"|"char"){return Err(format!("line {line}: unsupported cast target sys.{target}"));}
        let value=parse(inner[comma+1..].trim(),types,line)?;
        if !is_numeric(&value.ty)||!is_numeric(target){return Err(format!("line {line}: casts currently require numeric types"));}
        return Ok(Typed{c:format!("(({})({}))",ctype(target),value.c),ty:target.into()});
    }
    let tokens=Lexer::new(src).tokens().map_err(|e|format!("line {line}: {e}"))?;
    let mut parser=Parser{tokens,at:0,types};
    let value=parser.expression(0).map_err(|e|format!("line {line}: {e}"))?;
    if parser.peek()!=&Token::End{return Err(format!("line {line}: unexpected token after expression"));}
    Ok(value)
}
fn top_comma(s:&str)->Option<usize>{let(mut depth,mut quote,mut escape)=(0i32,None,false);for(i,c)in s.char_indices(){if let Some(q)=quote{if escape{escape=false;}else if c=='\\'{escape=true;}else if c==q{quote=None;}continue;}if c=='"'||c=='\''{quote=Some(c);}else if c=='('{depth+=1;}else if c==')'{depth-=1;}else if c==','&&depth==0{return Some(i);}}None}
fn ctype(t:&str)->&'static str{match canonical(t){"i8"=>"int8_t","u8"=>"uint8_t","i16"=>"int16_t","u16"=>"uint16_t","i32"=>"int32_t","u32"=>"uint32_t","i64"=>"int64_t","u64"=>"uint64_t","f32"=>"float","f64"=>"double","char"=>"char",_=>"int64_t"}}
fn encode_string(lit:&str)->Result<String,String>{
    let raw=lit.starts_with("r\"");
    let body=if raw{&lit[2..lit.len()-1]}else{&lit[1..lit.len()-1]};
    let decoded=if raw{body.to_string()}else{unescape(body)?};let mut out=String::from("\"");
    for c in decoded.chars(){match c{'\\'=>out.push_str("\\\\"),'"'=>out.push_str("\\\""),'\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),'\0'=>out.push_str("\\0"),c=>out.push(c)}}out.push('"');Ok(out)
}
fn encode_char(lit:&str)->Result<String,String>{
    let decoded=unescape(&lit[1..lit.len()-1])?;let mut cs=decoded.chars();let Some(c)=cs.next()else{return Err("empty character literal".into());};
    if cs.next().is_some()||!c.is_ascii(){return Err("character literals must contain one ASCII character".into());}
    Ok(match c{'\n'=>"'\\n'".into(),'\r'=>"'\\r'".into(),'\t'=>"'\\t'".into(),'\0'=>"'\\0'".into(),'\\'=>"'\\\\'".into(),'\''=>"'\\''".into(),c=>format!("'{c}'")})
}
fn unescape(s:&str)->Result<String,String>{let mut out=String::new();let mut i=s.chars();while let Some(c)=i.next(){if c!='\\'{out.push(c);continue;}match i.next(){Some('n')=>out.push('\n'),Some('r')=>out.push('\r'),Some('t')=>out.push('\t'),Some('0')=>out.push('\0'),Some('\\')=>out.push('\\'),Some('"')=>out.push('"'),Some('\'')=>out.push('\''),Some(x)=>return Err(format!("unsupported escape sequence \\\\{x}")),None=>return Err("incomplete escape sequence".into())}}Ok(out)}

pub fn can_assign(target:&str,value:&Typed,src:&str)->bool{
    if canonical(target)==canonical(&value.ty){return true;}
    if !is_numeric(target)||!is_numeric(&value.ty){return false;}
    if is_float(target){
        if !is_float(&value.ty){return true;}
        if (src.contains('.')||src.contains('e')||src.contains('E'))&&src.chars().all(|c|c.is_ascii_digit()||matches!(c,'.'|'e'|'E'|'+'|'-'|'_')){return true;}
        return width(target)>=width(&value.ty);
    }
    if is_float(&value.ty){return false;}
    if src.trim().parse::<i128>().is_ok(){
        let range=match canonical(target){"i8"=>Some((i8::MIN as i128,i8::MAX as i128)),"i16"=>Some((i16::MIN as i128,i16::MAX as i128)),"i32"=>Some((i32::MIN as i128,i32::MAX as i128)),"i64"=>Some((i64::MIN as i128,i64::MAX as i128)),_=>None};
        if let Some((min,max))=range{return src.trim().parse::<i128>().is_ok_and(|n|min<=n&&n<=max);}
        if unsigned(target){return src.trim().parse::<u128>().is_ok_and(|n|n<=match width(target){8=>u8::MAX as u128,16=>u16::MAX as u128,32=>u32::MAX as u128,_=>u64::MAX as u128});}
    }
    !unsigned(target)&&!unsigned(&value.ty)&&width(target)>=width(&value.ty)||unsigned(target)&&unsigned(&value.ty)&&width(target)>=width(&value.ty)
}
