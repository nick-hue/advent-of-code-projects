
#include "../../util.hpp"

constexpr char LIGHT_DRAGRAM = '[';
constexpr char WIRING = '(';
constexpr char JOLTAGE = '{';

// (0,2,3,4)
vector<int> ParsePart(string& word, char open_char, char close_char){

    word.erase(remove(word.begin(), word.end(), open_char), word.end());
    word.erase(remove(word.begin(), word.end(), close_char), word.end());

    vector<string> split_word = splitString(word, ',');
    vector<int> result;

    transform(split_word.begin(), split_word.end(), back_inserter(result),
            [](string& str) -> int { return stoi(str); });

    return result;
}

void switchBit(string& str, int index){
    str[index] = str[index] == '#'?'.':'#';
}

struct Line
{
    string current_diagram;
    string light_diagram;
    vector<vector<int>> wirings_list;
    vector<int> joltage;
} line ;

void printLine(Line line){
    printf("light diagram => %s\n", line.light_diagram.c_str());
    printf("wirings => ");
    for (auto& el : line.wirings_list){
        for (auto& e : el){ printf("%d,", e); }
        printf(" == ");
    }
    printf("\n");
    printf("joltage => ");
    for (auto& el : line.joltage){
        printf("%d,", el);
        printf(" == ");
    }
    printf("\n");
}

vector<Line> GetPartLines(vector<vector<string>>& split_lines){
    vector<Line> part_lines;
    for (auto& line : split_lines){
        Line part; 
        for (auto& word : line){ 
            // printf("%s - ", word.c_str()); 
            // check if its light diagram
            if (word.find(LIGHT_DRAGRAM) != std::string::npos) { part.light_diagram = word; }
            // check if its wirings
            else if (word.find(WIRING) != std::string::npos) { 
                part.wirings_list.emplace_back(ParsePart(word, '(', ')'));
            }
            else if (word.find(JOLTAGE) != std::string::npos) { 
                part.joltage = ParsePart(word, '{', '}');
            } else {
                printf("ERROR [%s]\n", word.c_str());
            } 
        } 
        // printf("\n");
        part.current_diagram = string (part.light_diagram.size(), '.');
        part.current_diagram[0] = '['; part.current_diagram[part.current_diagram.size()-1] = ']';
        // printf("size %ld\n", part.light_diagram.size());
        part_lines.emplace_back(part);
    }
    return part_lines;
}

string ApplyWir(string& str, vector<int> wir){
    for (auto& w : wir){
        switchBit(str, w);
    }
    return str;
}

int simulateCheck(int counter, Line part, vector<vector<int>>& wirings){
    if (part.current_diagram == part.light_diagram) { return counter; }
    printf("For counter %d\n", counter);
    printf("size %ld\n", wirings.size());
    printLine(part);
    for (auto& wir : wirings){
        printf("wir before : %s", part.current_diagram.c_str());
        ApplyWir(part.current_diagram, wir);
        printf("wir after  : %s", part.current_diagram.c_str());
        // remove current wir 
        vector<vector<int>> tmp_wir;
        copy(wirings.begin(), wirings.end(), tmp_wir.begin());

        tmp_wir.erase(std::remove(tmp_wir.begin(), tmp_wir.end(), wir), tmp_wir.end());
        return simulateCheck(counter + 1, part, tmp_wir);
    }
    // return -1;
    return -1;
}


int main() {
    auto lines = readInput("input_small.txt");
    //auto lines = readInput("input.txt");   

    vector<vector<string>> split_lines;
    for (auto& line : lines){ split_lines.emplace_back(splitString(line, ' ')); }

    vector<Line> part_lines = GetPartLines(split_lines);
    
    vector<vector<int>> parts_times;
    for (auto& l : part_lines){ 
        // printLine(l); 
        printf("For part with starting : %s\n", l.light_diagram.c_str());
        int counter = simulateCheck(0, l, l.wirings_list);
        printf("counter : %d\n", counter);
    }

    // string tetst = "#.##.";
    // printf("%s\n", tetst.c_str());
    // switchBit(tetst, 1);
    // printf("%s\n", tetst.c_str());

    // printf("%s\n", part_lines[0].current_diagram.c_str());
    // printf("%d\n", part_lines[0].current_diagram.size());




    return 0;
}

